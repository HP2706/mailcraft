#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${REFERENCE_RUNNER:-} == github-hosted && ${RUNNER_OS:-} == macOS &&
   ${RUNNER_ARCH:-} == X64 && $(id -un) == runner && ${REFERENCE_MODE:-} == direct-imap && $# == 2 ]] || exit 2
helper=$1
out=$2
tmp=$(mktemp -d "$RUNNER_TEMP/direct-imap.XXXXXX")
server=
cleanup() {
    if [[ -n "$server" ]]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
version=2.1.17
url="https://repo.maven.apache.org/maven2/com/icegreen/greenmail-standalone/$version/greenmail-standalone-$version.jar"
curl --silent --show-error --fail --location --max-time 60 --proto '=https' "$url" -o "$tmp/server.jar"
echo "305c86a4c0d116e601a65f4316f38065b398e82b84bca1c67216b012bdc72195  $tmp/server.jar" | shasum -a 256 -c - >/dev/null
java -Xmx100m -Dgreenmail.hostname=127.0.0.1 -Dgreenmail.imap.hostname=127.0.0.1 -Dgreenmail.imap.port=3143 \
    -Dgreenmail.smtp.hostname=127.0.0.1 -Dgreenmail.smtp.port=3025 -Dgreenmail.users.login=email \
    -Dgreenmail.users=studio:fixture-mail@example.test -jar "$tmp/server.jar" > "$tmp/server.log" 2>&1 &
server=$!
for _ in {1..20}; do
    kill -0 "$server" 2>/dev/null || { tail -n 8 "$tmp/server.log" >&2; exit 1; }
    if nc -z 127.0.0.1 3143 && nc -z 127.0.0.1 3025; then break; fi
    sleep 0.5
done
python3 - tooling/outlook/native-preview.eml > "$out/imap-fixture.json" <<'PY'
import imaplib
import json
import smtplib
import sys
from pathlib import Path

address = "studio@example.test"
fixture = Path(sys.argv[1]).read_bytes().replace(b"reader@sample.example", address.encode("ascii"))
with smtplib.SMTP("127.0.0.1", 3025, timeout=5) as smtp:
    refused = smtp.sendmail("sender@sample.example", [address], fixture.replace(b"\n", b"\r\n"))
    assert not refused, "SMTP recipient refused"
with imaplib.IMAP4("127.0.0.1", 3143, timeout=5) as imap:
    imap.login(address, "fixture-mail")
    assert imap.select("INBOX", readonly=True)[0] == "OK"
    response, ids = imap.search(None, "SUBJECT", '"Native preview fixture"')
    assert response == "OK" and ids[0].split(), "Synthetic message not visible over IMAP"
    print(json.dumps({"host": "127.0.0.1", "imap": 3143, "smtp": 3025, "delivered": len(ids[0].split())}))
PY
"$helper" direct-imap "$out"
