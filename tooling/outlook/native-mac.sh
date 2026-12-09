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
desktop=$(absolute_binary "$1")
bridge=$(absolute_binary "$2")
mkdir "$3"
evidence=$(cd "$3" && pwd)
scratch=$(mktemp -d)
profile="$scratch/profile"
settings="$profile/Library/Application Support/MailCraft"
app_pid=
stage=startup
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
    # This run's key stays inside its temporary profile. Only screenshots and the summary are retained.
    rm -rf "$scratch"
    jq -n --arg status "$outcome" --arg stage "$stage" \
        --argjson checks "$(printf '%s\n' "${passed[@]:-}" | jq -Rsc 'split("\n")|map(select(length>0))')" \
        '{status:$status,stage:$stage,verified:$checks,source:"MailCraft native window framebuffer via its control bridge",
          attachment_preview:{status:"unexercised",reason:"CI builds MailCraft and its control CLI. Content preview requires an external PhotoCraft or PdfCraft helper and an image/PDF fixture; the sample provides text and CSV attachments."}}' > "$evidence/native.json"
    [[ $code == 0 ]] || echo "Native window check failed during $stage" >&2
    exit "$code"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
mkdir -p "$settings" "$scratch/tmp"
# Request an ephemeral loopback port. If it is lost before bind, the new private key never appears.
port=$(perl -MIO::Socket::INET -e 'my $s=IO::Socket::INET->new(LocalAddr=>"127.0.0.1",LocalPort=>0,Listen=>1) or die $!; print $s->sockport')
# Assign a real temporary home to the child processes without changing the caller's HOME.
child_env=(env -i "HOME=$profile" "TMPDIR=$scratch/tmp/" "PATH=/usr/bin:/bin:/usr/sbin:/sbin" "LC_ALL=C" "MAILCRAFT_NO_PREFS=1")
"${child_env[@]}" "$desktop" --sample --control "$port" > "$scratch/desktop.log" 2>&1 &
app_pid=$!
deadline=$((SECONDS + 100))
while [[ ! -s "$settings/control-key.local-$port" ]]; do
    kill -0 "$app_pid" 2>/dev/null && (( SECONDS + 60 < deadline )) || exit 1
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
        jq -nc --arg name "$name" --argjson args "$args" '{jsonrpc:"2.0",id:2,method:"tools/call",params:{name:$name,arguments:$args}}'
    } | "${child_env[@]}" /usr/bin/perl -e 'alarm shift; exec @ARGV or die "bridge failed to start"' "$wait" \
          "$bridge" mcp --connect "127.0.0.1:$port" --allow input 2> "$scratch/bridge.log" |
        jq -esc 'map(select(.id==2))|select(length==1)|first.result|select(.isError==false)'
}
observe() {
    local expression=$1 until=$((SECONDS + 12))
    while (( SECONDS < until && SECONDS < deadline )); do
        kill -0 "$app_pid" 2>/dev/null || return 1
        if call ui_inspect '{}' | jq -e "(.content[] | select(.type==\"text\") | .text|fromjson) | $expression" >/dev/null; then
            return 0
        fi
        sleep 0.2
    done
    return 1
}
click() { call click "$(jq -nc --arg kind "$1" --argjson id "$2" '{kind:$kind,id:$id}')" >/dev/null; }
shot() {
    local target="$evidence/$1.png"
    call screenshot '{}' | jq -er '.content[]|select(.type=="image" and .mimeType=="image/png")|.data' |
        /usr/bin/base64 -D > "$target"
    # sips reads the PNG header through ImageIO. A tiny placeholder or empty frame is a failure.
    sips -g pixelWidth -g pixelHeight "$target" | awk '/pixelWidth:/{w=$2} /pixelHeight:/{h=$2} END{exit !(w>=320 && h>=240)}'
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

stage=compose
click module 0
observe '.view.module=="mail"'
call key '{"key":"N","cmd":true}' >/dev/null
observe '.composing and any(.items[];.kind=="composeBody")'
shot compose
passed+=(new-mail-keyboard)
stage=complete
outcome=passed
