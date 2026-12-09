#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Start a fresh independent review of an unpacked browser build on a graphical Mac.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
[[ $# -ge 1 ]] || { echo "Usage: $0 WEB_BUNDLE_DIR [EXTRA_SCENE ...]" >&2; exit 2; }
bundle=$(cd "$1" && pwd)
shift
[[ -s "$bundle/index.html" ]] || { echo "Missing browser entry point" >&2; exit 2; }
wasm=( "$bundle"/*_bg.wasm )
[[ ${#wasm[@]} == 1 && -s "${wasm[0]}" ]] || { echo "Expected a single browser WASM binary" >&2; exit 2; }
scenes=(inbox new-mail calendar-day calendar-three-day calendar-work-week calendar-week calendar-month calendar-list event-editor people tasks)
for extra in "$@"; do
    [[ "$extra" =~ ^[a-z][a-z0-9-]*$ ]] || { echo "Invalid scene ID" >&2; exit 2; }
    scenes+=("$extra")
done
required=$(printf '%s\n' "${scenes[@]}" | jq -Rs 'split("\n") | map(select(length>0)) | unique')
out=$(mktemp -d "${TMPDIR:-/tmp}/outlook-review.XXXXXXXX")
echo "Private review evidence: $out"
hash=$(shasum -a 256 "${wasm[0]}" | cut -d' ' -f1)
# A separate loopback port serves the candidate directly, even if the usual preview
# still points to an earlier download. The OS assigns the port.
python3 -u -m http.server 0 --bind 127.0.0.1 --directory "$bundle" >"$out/server.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
port=''
for ((i=0;i<50;i++)); do
    port=$(sed -nE 's/^Serving HTTP on .* port ([0-9]+) .*/\1/p' "$out/server.log" | head -1)
    [[ -n "$port" ]] && break
    kill -0 "$server" 2>/dev/null || break
    sleep 0.1
done
[[ "$port" =~ ^[0-9]+$ ]] || { echo "Candidate server failed to start" >&2; exit 1; }
url="http://127.0.0.1:$port"
served_hash=$(curl --noproxy '*' -fsS "$url/$(basename "${wasm[0]}")" | shasum -a 256 | cut -d' ' -f1)
[[ "$served_hash" == "$hash" ]] || { echo "Candidate bytes differ" >&2; exit 1; }
jq -n --arg url "$url/?sample" --arg wasm "$hash" --argjson scenes "$required" \
    '{url:$url,wasm_sha256:$wasm,scenes:$scenes}' > "$out/build.json"
cat "$here/reviewer.md" > "$out/request.txt"
printf '\nPrivate evidence directory: %s\n' "$out" >> "$out/request.txt"
cat "$out/build.json" >> "$out/request.txt"
# Preserve diagnostics locally; the reviewer writes its final structured result separately.
codex exec --ephemeral -C "$repo" --add-dir "$out" --sandbox workspace-write \
    --output-schema "$here/review-schema.json" -o "$out/review.json" - \
    < "$out/request.txt" > "$out/agent.log" 2>&1
bash "$here/check-review.sh" "$out"
