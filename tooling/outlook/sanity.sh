#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Exercises the evidence pipeline with a fabricated transcript and solid-color frames.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/refs"
cat > "$scratch/renderer" <<'STUB'
#!/usr/bin/env bash
set -eu
jq -rc 'select(.method) | .method + ": " + ({ok:true,result:(
    if .method=="ui.inspect" then {ui:{theme:"dark"},window:[1512,949],view:{module:"mail"},selection:{messages:[101]}}
    elif .params.command=="mail.get" then {subject:"Re: Project review",from:"Morgan Hale <morgan@example.test>",to:"Taylor <studio@example.test>",read:true,attachments:[]}
    else {} end)}|tojson)' "$1"
ffmpeg -v error -threads 1 -filter_threads 1 -f lavfi -i color=black:s=3024x1898 -frames:v 1 -threads 1 inbox.png
STUB
chmod +x "$scratch/renderer"
"$here/check.sh" capture "$scratch/renderer" "$scratch/captures" inbox
cp "$scratch/captures/inbox.png" "$scratch/refs/inbox.png"
echo '{"inbox":{"provenance":"Fabricated self-test","build":"16.115.26111533","theme":"dark","viewport":[1512,949],"scale":2}}' > "$scratch/refs/references.json"
compare() { "$here/check.sh" report "$scratch/captures" "$scratch/refs" "$scratch/$1" >/dev/null; }
compare same
jq -e '.state_verified==1 and .paired==1 and .identical_rgb==1' "$scratch/same/report.json" >/dev/null
"$here/check.sh" exact "$scratch/same" inbox >/dev/null
if "$here/check.sh" exact "$scratch/same" >/dev/null; then echo "Incomplete inventory passed as exact" >&2; exit 1; fi
ffmpeg -v error -y -threads 1 -filter_threads 1 -f lavfi -i color=white:s=3024x1898 -frames:v 1 -threads 1 "$scratch/refs/inbox.png"
compare different
jq -e '.paired==1 and .identical_rgb==0 and (.states[]|select(.id=="inbox")|.pixels.psnr_db < 1)' "$scratch/different/report.json" >/dev/null
if "$here/check.sh" exact "$scratch/different" inbox >/dev/null; then echo "Different pixels passed as exact" >&2; exit 1; fi
mv "$scratch/refs/references.json" "$scratch/refs/unused.json"
compare missing
jq -e '.paired==0 and .state_verified==1' "$scratch/missing/report.json" >/dev/null
sed 's/"messages":\[101\]/"messages":[]/g' "$scratch/captures/inbox.log" > "$scratch/incorrect"
mv "$scratch/incorrect" "$scratch/captures/inbox.log"
if compare wrong; then echo "Incorrect selection passed" >&2; exit 1; fi
jq -e '.paired==0 and .state_verified==0 and (.states[]|select(.id=="inbox")|.state_check=="failed")' "$scratch/wrong/report.json" >/dev/null
# Hand-drawn blocks exercise the fixed inbox border/color probes. Changing the
# central message area must leave every measured chrome landmark unchanged.
frame() {
    local output=$1 search_x=$2 body_color=$3
    ffmpeg -v error -threads 1 -filter_threads 1 -f lavfi -i color=gray:s=3024x1898 \
        -vf "format=rgb24,drawbox=x=0:y=0:w=3024:h=104:c=black:t=fill,drawbox=x=$search_x:y=16:w=1208:h=72:c=0x333333:t=fill,drawbox=x=656:y=208:w=496:h=1674:c=0x1f1f1f:t=fill,drawbox=x=1168:y=208:w=1840:h=1674:c=0x1f1f1f:t=fill,drawbox=x=1480:y=395:w=1050:h=680:c=$body_color:t=fill" \
        -frames:v 1 -threads 1 "$output"
}
frame "$scratch/layout.png" 906 white
frame "$scratch/body.png" 906 pink
frame "$scratch/shifted.png" 932 white
"$here/chrome.sh" "$scratch/layout.png" "$scratch/body.png" |
    jq -e '.matching_colors==.color_count and .matching_boundaries==.boundary_count' >/dev/null
"$here/chrome.sh" "$scratch/layout.png" "$scratch/shifted.png" |
    jq -e '.matching_colors==.color_count and .matching_boundaries==.boundary_count-2' >/dev/null
echo "Evidence self-test passed (equal, different, missing reference, wrong state, content-independent geometry, shifted search)"
