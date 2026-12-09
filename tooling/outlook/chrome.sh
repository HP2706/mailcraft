#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
rows() {
    # Stack four single-pixel strips into one tiny raw RGB frame.
    ffmpeg -nostdin -v error -threads 1 -i "$1" -filter_complex_threads 1 \
        -filter_complex '[0:v]scale=1512:949:flags=neighbor,format=rgb24,split=4[a][b][c][d];[a]crop=1512:1:0:26[t];[b]crop=1512:1:0:53[u];[c]crop=1512:1:0:104[v];[d]crop=1512:1:0:940[w];[t][u][v][w]vstack=inputs=4' \
        -frames:v 1 -threads 1 -f rawvideo -pix_fmt rgb24 - |
        od -An -v -tu1 | jq -sc 'select(length==1512*4*3) | [.[0:4536],.[4536:9072],.[9072:13608],.[13608:18144]]'
}
[[ $# == 2 ]] || { echo "Usage: chrome.sh REFERENCE.png CANDIDATE.png" >&2; exit 1; }
for frame in "$@"; do
    size=$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=p=0:s=x "$frame")
    [[ "$size" == 3024x1898 ]] || { echo "Expected a 3024 × 1898 paired inbox" >&2; exit 1; }
done
{ rows "$1"; rows "$2"; } | jq -es -f "$here/chrome.jq"
