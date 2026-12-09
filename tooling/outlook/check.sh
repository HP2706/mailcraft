#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
inventory() { jq -n -f "$here/scenes.jq"; }
die() { echo "$*" >&2; exit 1; }

# Each capture uses a new directory and process, so a failed run cannot reuse an old PNG.
capture() {
    local renderer=$1 output=$2 filter=${3:-} id code scene
    [[ -x "$renderer" ]] || die "Expected an executable ui_shot"
    renderer=$(cd "$(dirname "$renderer")" && pwd)/$(basename "$renderer")
    mkdir "$output" || die "Choose a new capture directory"
    cd "$output"
    jq -n --arg binary_sha256 "$(shasum -a 256 "$renderer" | cut -d" " -f1)" \
          --arg harness_revision "$(git -C "$here" rev-parse HEAD 2>/dev/null || echo unknown)" \
          '{renderer_sha256:$binary_sha256,harness_checkout:$harness_revision}' > run.json
    inventory | jq -e --arg filter "$filter" 'map(select(.steps != null and ($filter == "" or .id == $filter))) | select(length > 0)' > scenes.json
    local events='{}'
    if jq -e 'any(..|objects; has("fixtureEvent"))' scenes.json >/dev/null; then
        # Resolve event IDs from the renderer's sample mailbox, so a change in seed order is harmless.
        echo '{"method":"engine.execute","params":{"command":"calendar.list","params":{"from":"2026-10-12","to":"2026-10-18"}}}' > calendar-fixture.jsonl
        UI_SHOT_FULL=1 "$renderer" calendar-fixture.jsonl > calendar-fixture.log
        events=$(jq -Rsc 'split("\n") | map(select(startswith("engine.execute: ")) | ltrimstr("engine.execute: ") | fromjson | select(.ok)) |
            first.result.events | group_by(.title) | map(select(map(.id)|unique|length==1) | {key:.[0].title,value:.[0].id}) | from_entries' calendar-fixture.log)
    fi
    while read -r id; do

        scene=$(jq -c --arg id "$id" '.[] | select(.id==$id)' scenes.json)
        jq -nc --argjson scene "$scene" --argjson events "$events" '
          {width:1512,height:949,scale:2,locale:"en-US",overlayScrollBars:true},
          {method:"engine.execute",params:{command:"ui.theme",params:{value:"dark"}}},
          {method:"engine.execute",params:{command:"ui.dismissReminder",params:{all:true}}},
          ($scene.steps[] | walk(if type=="object" and has("fixtureEvent") then ($events[.fixtureEvent] // error("missing sample event")) else . end)),{steps:4},{method:"ui.inspect"},{shot:($scene.id+".png")}
        ' > "$id.jsonl"
        code=0
        UI_SHOT_FULL=1 "$renderer" "$id.jsonl" > "$id.log" 2> "$id.stderr" || code=$?
        echo "$code" > "$id.exit"
    done < <(jq -r '.[].id' scenes.json)
}

# A valid transcript contains a successful response for every dispatched method, in order.
# The terminal assertion checks the state after the events have reached the UI.
state_result() {
    local dir=$1 id=$2 assertion=$3
    [[ -f "$dir/$id.exit" && $(cat "$dir/$id.exit") == 0 && -s "$dir/$id.png" ]] || return 1
    local expected
    expected=$(jq -sc '[.[] | select(.method or .expectLabel) | {method:(.method // "ui.assertLabel"),equals:(.expectFields // {}),entry:.expectItem}]' "$dir/$id.jsonl") || return 1
    jq -Rsc --argjson methods "$expected" '
        split("\n") | map(capture("^(?<method>[A-Za-z.]+): (?<reply>\\{.*\\})$")? |
                          .reply |= fromjson) |
        . as $records | select(map(.method) == ($methods|map(.method)) and all(.[]; .reply.ok == true)) |
        select(all(range(0;length); . as $i | all($methods[$i].equals|to_entries[]; . as $e |
          $records[$i].reply.result[$e.key] == $e.value) and
          ($methods[$i].entry as $expect | $expect == null or
           any($records[$i].reply.result[$expect.field][]?; . as $row |
               all($expect.item|to_entries[]; . as $e | $row[$e.key] == $e.value))))) |
        last | select(.method=="ui.inspect") | .reply.result
    ' "$dir/$id.log" | jq -se "length == 1 and (.[0] | .window == [1512,949] and .ui.theme == \"dark\" and ($assertion))" >/dev/null
}

dimensions() {
    ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=p=0:s=x "$1"
}

# gbrp makes PSNR evaluate the actual red, green and blue channels without subsampling.
# The difference PNG records the absolute per-channel delta at every corresponding pixel.
pixels() {
    local before=$1 after=$2 diff=$3 stats
    stats=$(ffmpeg -nostdin -v error -threads 1 -i "$before" -threads 1 -i "$after" -filter_complex_threads 1 \
        -filter_complex '[0:v]format=gbrp,split[a][c];[1:v]format=gbrp,split[b][d];[a][b]psnr=stats_file=-[metric];[c][d]blend=all_mode=difference,format=rgb24[diff]' \
        -map '[metric]' -frames:v 1 -f null /dev/null -map '[diff]' -frames:v 1 -threads 1 "$diff")
    local psnr
    psnr=$(sed -n 's/.*psnr_avg:\([^ ]*\).*/\1/p' <<< "$stats")
    [[ "$psnr" == inf || "$psnr" =~ ^[0-9]+([.][0-9]+)?$ ]] || return 1
    jq -nc --arg psnr "$psnr" '{identical_rgb:($psnr=="inf"),psnr_db:(if $psnr=="inf" then null else ($psnr|tonumber) end)}'
}

report() {
    local captures=$1 refs=$2 output=$3 id scene check source metrics visual reference script_kind filter
    mkdir "$output" || die "Choose a new report directory"
    local failed=0
    if [[ -f "$refs/references.json" ]]; then
        jq -e 'type=="object"' "$refs/references.json" >/dev/null || die "Invalid reference manifest"
    fi
    [[ -s "$captures/scenes.json" ]] || die "Missing capture inventory"
    jq -e '(.renderer_sha256|type=="string" and test("^[0-9a-f]{64}$")) and (.harness_checkout|type=="string" and length>0)' \
        "$captures/run.json" >/dev/null || die "Missing capture provenance"
    while read -r scene; do
        id=$(jq -r '.id' <<< "$scene")
        check=unexercised; script_kind=none; visual=missing_capture; source=null; metrics=null
        if jq -e '.steps != null' <<< "$scene" >/dev/null; then
            script_kind=$(jq -r 'if any(.steps[];.method=="engine.execute") then "command_or_mixed" else "pointer_or_keyboard" end' <<< "$scene")
            if jq -e --arg id "$id" 'any(.[];.id==$id)' "$captures/scenes.json" >/dev/null; then
                if jq -e --argjson scene "$scene" 'any(.[]; .==$scene)' "$captures/scenes.json" >/dev/null &&
                   state_result "$captures" "$id" "$(jq -r '.assert' <<< "$scene")"; then check=passed
                else check=failed; failed=1; fi
            else check=not_run; fi
        fi
        if [[ "$check" == passed ]]; then
            visual=missing_reference
            if [[ -f "$refs/references.json" ]] && source=$(jq -ce --arg id "$id" '.[$id] // empty' "$refs/references.json"); then
                reference="$refs/$id.png"
                # Cropped public illustrations and different theme/build captures need their own protocol.
                if ! jq -e '.build=="16.115.26111533" and .theme=="dark" and .viewport==[1512,949] and .scale==2 and (.provenance|type=="string" and length>0)' <<< "$source" >/dev/null; then
                    visual=unmatched_reference
                elif [[ ! -s "$reference" ]]; then visual=missing_reference
                elif [[ $(dimensions "$reference") != 3024x1898 || $(dimensions "$captures/$id.png") != 3024x1898 ]]; then visual=dimension_mismatch; failed=1
                elif metrics=$(pixels "$reference" "$captures/$id.png" "$output/$id.diff.png"); then visual=compared
                    if [[ "$id" == inbox ]]; then
                        if "$here/chrome.sh" "$reference" "$captures/$id.png" > "$output/inbox.chrome.json"; then
                            metrics=$(jq -c --slurpfile chrome "$output/inbox.chrome.json" '. + {chrome:$chrome[0]}' <<< "$metrics")
                        else visual=comparison_failed; failed=1; fi
                    fi
                else visual=comparison_failed; failed=1; fi
            fi
        elif [[ "$check" == failed ]]; then visual=unverified_state; fi
        jq -nc --arg id "$id" --arg surface "$(jq -r '.surface' <<< "$scene")" --arg check "$check" --arg script_kind "$script_kind" \
            --arg visual "$visual" --argjson source "${source:-null}" --argjson metrics "${metrics:-null}" \
            '{id:$id,surface:$surface,exercise:$script_kind,state_check:$check,visual:$visual,reference:$source,pixels:$metrics}' >> "$output/states.jsonl"
    done < <(inventory | jq -c '.[]')
    jq -s --slurpfile capture "$captures/run.json" --arg revision "$(git -C "$here" rev-parse HEAD 2>/dev/null || echo unknown)" \
        '{capture:$capture[0],comparison_revision:$revision,inventoried:length,scripted:map(select(.exercise!="none"))|length,state_verified:map(select(.state_check=="passed"))|length,
           paired:map(select(.visual=="compared"))|length,identical_rgb:map(select(.pixels.identical_rgb==true))|length,states:.}' \
           "$output/states.jsonl" > "$output/report.json"
    jq -r --arg captures "$(cd "$captures" && pwd -P)" --arg references "$(cd "$refs" 2>/dev/null && pwd -P || true)" \
        --arg report "$(cd "$output" && pwd -P)" -f "$here/report.jq" "$output/report.json" > "$output/index.html"
    jq 'del(.states)' "$output/report.json"
    return "$failed"
}

# A complete capture and a successful comparison can still produce different pixels.
exact() {
    local report_dir=$1 state=${2:-}
    local expected
    expected=$(inventory | jq -ce --arg id "$state" '[.[] | select($id == "" or .id == $id) | .id] | select(length > 0)') || die "Unknown comparison state: $state"
    jq -e --argjson expected "$expected" '
        .states as $states |
        [$expected[] as $id | ([$states[] | select(.id == $id)]) as $rows |
            select(($rows|length) != 1 or $rows[0].state_check != "passed" or
                   $rows[0].visual != "compared" or $rows[0].pixels.identical_rgb != true) |
            {id:$id, state:$rows[0].state_check, visual:$rows[0].visual, identical_rgb:$rows[0].pixels.identical_rgb}
        ] | {required:($expected|length), unmatched:.} | ., (.unmatched|length==0)
    ' "$report_dir/report.json"
}

case ${1:-} in
    list) inventory ;;
    capture) [[ $# -ge 3 && $# -le 4 ]] || die "capture UI_SHOT NEW_DIR [STATE]"; capture "${@:2}" ;;
    report) [[ $# == 4 ]] || die "report CAPTURES LOCAL_REFERENCE_DIR NEW_REPORT_DIR"; report "${@:2}" ;;
    pixels) [[ $# == 4 ]] || die "pixels REFERENCE CANDIDATE NEW_DIFF"; pixels "$2" "$3" "$4" ;;
    exact) [[ $# == 2 || $# == 3 ]] || die "Usage: exact REPORT_DIR [STATE]"; exact "${@:2}" ;;
    *) die "Use list, capture UI_SHOT NEW_DIR [STATE], report CAPTURES LOCAL_REFERENCE_DIR NEW_REPORT_DIR, or exact REPORT_DIR [STATE]" ;;
esac
