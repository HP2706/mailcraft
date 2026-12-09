#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
set -euo pipefail
dir=${1:?Usage: check-review.sh REVIEW_DIRECTORY}
jq -e --slurpfile build "$dir/build.json" '
    (.scenes | type == "array") and
    ([.scenes[].id] | sort) == ($build[0].scenes | sort) and
    all(.scenes[]; (.id | test("^[a-z][a-z0-9-]*$")) and
        (.notes | type == "string" and length > 0) and
        (.verdict == "match" or .verdict == "mismatch" or .verdict == "blocked"))
' "$dir/review.json" >/dev/null || { echo "Incomplete review inventory" >&2; exit 1; }
jq -r '.scenes[] | [.id, .verdict, .notes] | @tsv' "$dir/review.json"
while IFS= read -r scene; do
    for side in outlook clone; do
        file="$dir/$scene.$side.png"
        [[ -s "$file" ]] && sips -g format -g pixelWidth -g pixelHeight "$file" 2>/dev/null |
            awk '/format:/{p=($2=="png")} /pixelWidth:/{w=$2} /pixelHeight:/{h=$2} END{exit !(p && w>0 && h>0)}' ||
            { echo "Missing or unreadable image: $file" >&2; exit 1; }
    done
done < <(jq -r '.scenes[] | select(.verdict != "blocked") | .id' "$dir/review.json")
jq -e 'all(.scenes[]; .verdict == "match")' "$dir/review.json" >/dev/null
