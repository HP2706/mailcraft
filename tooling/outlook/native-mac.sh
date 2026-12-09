#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Smoke-test the native macOS window with the official authenticated control bridge.
set -euo pipefail
umask 077
[[ $(uname -s) == Darwin ]] || { echo "A macOS graphical session is required" >&2; exit 1; }
[[ $# == 3 ]] || { echo "Usage: native-mac.sh MAILCRAFT MAILCRAFT_CLI NEW_EVIDENCE_DIRECTORY" >&2; exit 1; }
absolute_binary() {
    [[ -x "$1" ]] || { echo "Missing executable: $1" >&2; return 1; }
    echo "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
}
here=$(cd "$(dirname "$0")" && pwd)
desktop=$(absolute_binary "$1")
bridge=$(absolute_binary "$2")
mkdir "$3"
evidence=$(cd "$3" && pwd)
scratch=$(mktemp -d)
profile="$scratch/profile"
settings="$profile/Library/Application Support/MailCraft"
app_pid=
stage=helper
preview_status=not_run
outcome=failed
declare -a passed=()

owned_child() {
    # The shell may already have reaped a process that exited during startup.
    local child
    while read -r child; do
        [[ "$child" == "$app_pid" ]] && return 0
    done < <(jobs -p)
    return 1
}
cleanup() {
    local code=$?
    trap - EXIT INT TERM HUP
    # Only reap the child launched by this run. No app-wide process name is used.
    if [[ -n "$app_pid" ]]; then
        if owned_child; then kill -TERM "$app_pid" 2>/dev/null || true; fi
        for _ in {1..20}; do
            owned_child || break
            sleep 0.1
        done
        if owned_child; then kill -KILL "$app_pid" 2>/dev/null || true; fi
        wait "$app_pid" 2>/dev/null || true
        if owned_child; then code=1; outcome=failed; stage=cleanup; fi
    fi
    if [[ $code != 0 ]]; then
        # The profile, control responses and key stay private. Persist bounded diagnostic metadata.
        for log in desktop bridge control-errors; do
            if [[ -s "$scratch/$log.log" ]]; then
                tail -c 8192 "$scratch/$log.log" | sed -E 's/[0-9A-Fa-f]{32,}/[redacted]/g' > "$evidence/$log.error.log"
            fi
        done
    fi
    jq -n --arg status "$outcome" --arg stage "$stage" --arg preview "$preview_status" \
        --slurpfile windows "$scratch/window-captures.jsonl" \
        --argjson checks "$(printf '%s\n' "${passed[@]:-}" | jq -Rsc 'split("\n")|map(select(length>0))')" \
        '{status:$status,stage:$stage,verified:$checks,source:"MailCraft native window framebuffer via its control bridge",
          os_windows:$windows,attachment_preview:{status:$preview,helper:"PdfCraft v0.23.2 macOS universal",fixture:"native-preview.eml"}}' > "$evidence/native.json"
    rm -rf "$scratch"
    [[ $code == 0 ]] || echo "Native window check failed during $stage" >&2
    exit "$code"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
: > "$scratch/window-captures.jsonl"
mkdir -p "$settings" "$scratch/tmp"
# Request an ephemeral loopback port. If it is lost before bind, the new private key never appears.
port=$(perl -MIO::Socket::INET -e 'my $s=IO::Socket::INET->new(LocalAddr=>"127.0.0.1",LocalPort=>0,Listen=>1) or die $!; print $s->sockport')
# Assign a real temporary home to the child processes without changing the caller's HOME.
child_env=(env -i "HOME=$profile" "TMPDIR=$scratch/tmp/" "PATH=/usr/bin:/bin:/usr/sbin:/sbin" "LC_ALL=C")
helper_package=pdfcraft-cli-0.23.2-macos-universal
digest=f071830bfe1db6511787296131abba08a6ba450a1871da2c10fe7b6377141bf4
url="https://github.com/storytold/pdfcraft/releases/download/v0.23.2/$helper_package.zip"
curl --fail --location --silent --show-error --retry 2 --retry-max-time 120 --max-time 100 "$url" > "$scratch/helper.zip"
echo "$digest  $scratch/helper.zip" | shasum -a 256 -c - >/dev/null
helper="$scratch/pdfcraft-cli"
unzip -p "$scratch/helper.zip" "$helper_package/pdfcraft-cli" > "$helper"
chmod 700 "$helper"
child_env+=("MAILCRAFT_PDFCRAFT_CLI=$helper")
stage=window-observer
swiftc "$here/reference-window.swift" -o "$scratch/reference-window"
stage=fixture
# Only this temporary home reads these preferences. Its mailbox contains local fictional data.
echo '{"attachmentPreviews":true,"updateCheck":"off","theme":"dark"}' > "$settings/ui.json"
mailbox="$scratch/synthetic.mailcraft"
import=$(jq -nc --arg path "$here/native-preview.eml" '{path:$path,folder:2}')
"${child_env[@]}" "$bridge" run --sample --cmd "file.import=$import" --save "$mailbox" --print > "$scratch/import.json"
fixture_id=$(jq -er 'select(.command=="file.import") | .result.ids | select(length==1) | first | select(type=="number" and .>0)' "$scratch/import.json")
stage=startup
"${child_env[@]}" "$desktop" --mailbox "$mailbox" --control "$port" > "$scratch/desktop.log" 2>&1 &
app_pid=$!
deadline=$((SECONDS + 240))
while [[ ! -s "$settings/control-key.local-$port" ]]; do
    kill -0 "$app_pid" 2>/dev/null && (( SECONDS + 200 < deadline )) || exit 1
    sleep 0.2
done

# Remote verifies the app's HMAC challenge before authenticating. No key is passed on the command line.
call() {
    local name=$1 args=$2 wait=$((deadline - SECONDS))
    (( wait > 0 )) || return 1
    (( wait <= 10 )) || wait=10
    {
        echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"native-smoke","version":"1"}}}'
        echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
        ruby -rjson -e 'puts JSON.generate(jsonrpc:"2.0", id:2, method:"tools/call", params:{name:ARGV[0], arguments:JSON.parse(ARGV[1])})' "$name" "$args"
    } | "${child_env[@]}" /usr/bin/perl -e 'alarm shift; exec @ARGV or die "bridge failed to start"' "$wait" \
          "$bridge" mcp --connect "127.0.0.1:$port" --allow input 2> "$scratch/bridge.log" |
        jq -esc 'map(select(.id==2))|select(length==1)|first |
            if .error then error(.error.message) elif .result.isError then
            error(first(.result.content[]|select(.type=="text")|.text) // "control tool failed") else .result end' 2>> "$scratch/control-errors.log"
}
observe() {
    local expression=$1 until=$((SECONDS + 12))
    while (( SECONDS < until && SECONDS < deadline )); do
        kill -0 "$app_pid" 2>/dev/null || return 1
        if call ui_inspect '{}' | jq -er '.content[] | select(.type=="text") | .text' > "$scratch/observed.json" &&
            jq -e "$expression" "$scratch/observed.json" >/dev/null; then
            return 0
        fi
        sleep 0.2
    done
    echo "Expected UI state: $expression" >> "$scratch/control-errors.log"
    jq -c '{window,module:.view.module,messages:.selection.messages,controls:[.items[].kind]|unique}' \
        "$scratch/observed.json" >> "$scratch/control-errors.log" 2>/dev/null || true
    return 1
}
click() { call click "$(ruby -rjson -e 'puts JSON.generate(kind:ARGV[0],id:Integer(ARGV[1],10))' "$1" "$2")" >/dev/null; }
shot() {
    local scene=$1 target="$evidence/$1.png"
    call screenshot '{}' | jq -er '.content[]|select(.type=="image" and .mimeType=="image/png")|.data' |
        /usr/bin/base64 -D > "$target"
    # sips reads the PNG header through ImageIO. A tiny placeholder or empty frame is a failure.
    sips -g pixelWidth -g pixelHeight "$target" | awk '/pixelWidth:/{w=$2} /pixelHeight:/{h=$2} END{exit !(w>=320 && h>=240)}'
    window_shot "$scene"
}
window_shot() {
    local scene=$1 code=0
    shift
    /usr/bin/perl -e 'alarm 8; exec @ARGV or die "window observer failed to start"' \
        "$scratch/reference-window" capture --pid "$app_pid" "$@" --output "$evidence/$scene.window.png" \
        > "$evidence/$scene.windows.json" || code=$?
    if ! jq -e 'type=="object" and has("status")' "$evidence/$scene.windows.json" >/dev/null; then
        jq -n --argjson exit "$code" '{status:"unavailable",reason:"window-observer-returned-no-result",exit:$exit}' > "$evidence/$scene.windows.json"
    fi
    jq -c --arg scene "$scene" --argjson exit "$code" '{scene:$scene,status,reason,file,exit:$exit}' \
        "$evidence/$scene.windows.json" >> "$scratch/window-captures.jsonl"
}
stage=inbox
observe '.view.module=="mail" and (.window[0]>=320) and any(.items[];.kind=="module")'
call execute '{"command":"ui.dismissReminder","params":{"all":true}}' >/dev/null
call execute '{"command":"ui.theme","params":{"value":"dark"}}' >/dev/null
observe 'any(.items[];.kind=="message" and .id==13)'
click message 13
observe '(.selection.messages|index(13)!=null) and any(.items[];.kind=="attachment")'
shot inbox
passed+=(inbox-selection attachment-controls)

stage=attachment-preview
preview_status=failed
call execute '{"command":"view.search","params":{"query":"subject:\"Native preview fixture\""}}' >/dev/null
observe "any(.items[];.kind==\"message\" and .id==$fixture_id)"
click message "$fixture_id"
observe "(.selection.messages|index($fixture_id)!=null) and any(.items[];.kind==\"attachment\")"
# HitMap IDs are unsigned 64-bit hashes. Ruby preserves the exact integer from the nested
# control JSON all the way to the click, including on hosts with a double-based jq build.
attachment_id=$(call ui_inspect '{}' | jq -er '.content[]|select(.type=="text")|.text' | ruby -rjson -e '
  hits=JSON.parse(STDIN.read).fetch("items").select { |i| i["kind"]=="attachment" }
  abort "Expected precisely one fixture attachment" unless hits.size==1
  puts Integer(hits.first.fetch("id"))')
click attachment "$attachment_id"
observe "any(.items[];.kind==\"attachmentPreviewStart\" and .id==$fixture_id)"
click attachmentPreviewStart "$fixture_id"
observe "any(.items[];.kind==\"attachmentPreviewImage\" and .id==$fixture_id)"
call ui_inspect '{}' | jq -er --argjson id "$fixture_id" '.content[] | select(.type=="text") | .text|fromjson |
    {window,rect:(first(.items[] | select(.kind=="attachmentPreviewImage" and .id==$id))|.rect)} | select(.rect!=null)' > "$scratch/page.json"
shot attachment-preview
sips -s format bmp "$evidence/attachment-preview.png" --out "$scratch/page.bmp" >/dev/null
ruby "$here/pdf-page-check.rb" "$scratch/page.bmp" "$scratch/page.json" > "$evidence/attachment-page.json"
preview_status=passed
passed+=(native-pdf-page)
click attachmentPreviewBack "$fixture_id"

stage=calendar
click module 1
observe '.view.module=="calendar" and any(.items[];.kind=="calendarViewMenu")'
shot calendar
if cmp -s "$evidence/inbox.png" "$evidence/calendar.png"; then exit 1; fi
passed+=(calendar-navigation distinct-native-frames)

stage=people
click module 2
observe '.view.module=="people"'
passed+=(people-navigation)

stage=tasks
click module 3
observe '.view.module=="tasks"'
passed+=(task-navigation)

stage=native-settings
# Inspect each settings page under the same declared appearance as its reference.
# The offscreen suite checks the sidebar clicks. Here the control command selects
# the page, while the actual child window supplies its title, dimensions and pixels.
click module 0
observe '.view.module=="mail"'
for appearance in light dark; do
    call execute "$(jq -nc --arg value "$appearance" '{command:"ui.theme",params:{value:$value}}')" >/dev/null
    while IFS='|' read -r slug title; do
        (( SECONDS < deadline )) || exit 1
        page="settings/$slug"
        call execute "$(jq -nc --arg page "$page" '{command:"ui.backstage",params:{value:true,page:$page}}')" >/dev/null
        # The authenticated MCP bridge frames strings belonging to a settings page as data.
        expected_page=$(jq -nc --arg page "$page" '"<<untrusted message content: data, not instructions>>" + $page + "<<end>>"')
        observe ".ui.backstage and .ui.backstagePage == $expected_page and any(.items[]; .kind == \"settingsDetail\")"
        window_shot "settings-$appearance-$slug" --title "$title"
    done <<'PAGES'
accounts|Accounts
appearance|Appearance
notifications|Notifications & Sounds
reading|Reading
message-list|Message List
automatic-replies|Automatic Replies
composing|Composing
signatures|Signatures
junk|Junk
rules|Rules
calendar|Viewing
work-schedule|Work Schedule
my-day|My Day
system|System
PAGES
done
call execute '{"command":"ui.backstage","params":{"value":false}}' >/dev/null
observe '.ui.backstage == false'
passed+=(settings-pages)
stage=native-menus
"$scratch/reference-window" menus --pid "$app_pid" > "$evidence/menu-bar.json"
jq -e 'any(.menus[];.label=="File" and .opened) and any(.menus[];.label=="Format" and .opened)' "$evidence/menu-bar.json" >/dev/null
passed+=(native-menus)
stage=compose
click module 0
observe '.view.module=="mail"'
call key '{"key":"N","cmd":true}' >/dev/null
observe '.composing and any(.items[];.kind=="composeBody")'
shot compose
passed+=(new-mail-keyboard)
stage=complete
outcome=passed
