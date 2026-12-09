#!/usr/bin/env bash
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Run only through the manually dispatched workflow on a new hosted Intel Mac.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${REFERENCE_RUNNER:-} == github-hosted && ${RUNNER_OS:-} == macOS &&
   ${RUNNER_ARCH:-} == X64 && $(id -un) == runner && $(sw_vers -productVersion) == 26.* ]] || exit 2
out="$PWD/reference-output"
mkdir "$out"
[[ ! -e "$HOME/Library/Group Containers/UBF8T346G9.Office/Outlook" ]] || { echo 'Runner already has an Outlook profile'; exit 2; }
source_url='https://officecdnmac.microsoft.com/pr/C1297A47-86C4-4C1F-97FA-950631F94777/MacAutoupdate/Microsoft_Outlook_16.115.26111533_Updater.pkg'
pkg="$RUNNER_TEMP/Outlook.pkg"
app='/Applications/Microsoft Outlook.app'
helper="$RUNNER_TEMP/reference-window"
printf '%s\n' "$source_url" > "$out/source.txt"
sw_vers > "$out/os.txt"
curl --fail --location --silent --show-error --retry 2 --max-time 300 --proto '=https' --proto-redir '=https' --output "$pkg" "$source_url"
pkgutil --check-signature "$pkg" > "$out/package-signature.txt"
grep -Eq '^[[:space:]]*1\. Developer ID Installer: Microsoft Corporation \(UBF8T346G9\)' "$out/package-signature.txt"
grep -Fq 'Status: signed by a developer certificate issued by Apple for distribution' "$out/package-signature.txt"
grep -Fq 'Notarization: trusted by the Apple notary service' "$out/package-signature.txt"
sudo installer -pkg "$pkg" -target / > "$out/install.txt"
codesign --verify --strict -R='anchor apple generic and certificate leaf[subject.OU] = "UBF8T346G9" and identifier "com.microsoft.Outlook"' "$app"
codesign -dv --verbose=2 "$app" 2> "$out/app-signature.txt"
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist")
build=$(/usr/libexec/PlistBuddy -c 'Print CFBundleVersion' "$app/Contents/Info.plist")
printf '%s (%s)\n' "$version" "$build" > "$out/version.txt"
[[ $version == 16.115.1 && $build == 16.115.26111533 ]]

if [[ ${REFERENCE_MODE:-anonymous} == direct-imap ]]; then
    cp tooling/outlook/reference-window.swift "$RUNNER_TEMP/main.swift"
    swiftc -D OUTLOOK_DIRECT_IMAP "$RUNNER_TEMP/main.swift" tooling/outlook/direct-imap.swift -o "$helper"
else
    swiftc tooling/outlook/reference-window.swift -o "$helper"
fi
trap '"$helper" quit >/dev/null 2>&1 || true' EXIT

capture() {
    local state=$1 title=${2:-} wid pid
    "$helper" inspect > "$out/$state.json"
    wid=$(jq -er --arg title "$title" '[.windows[] | select($title=="" or .title==$title)][0].id' "$out/$state.json") || { echo "$state: no visible Outlook window" >> "$out/probe.txt"; return 1; }
    pid=$(jq -er '.pid' "$out/$state.json") || return 1
    "$helper" capture --pid "$pid" --window-id "$wid" --output "$out/$state.png" > "$out/$state-capture.json"
}

launch() {
    "$helper" quit
    "$helper" appearance "$1"
    open -a "$app"
    for _ in {1..35}; do
        if "$helper" inspect | jq -e '.windows|length>0' >/dev/null; then
            sleep 3
            return
        fi
        sleep 1
    done
}

# System appearance alone can leave Outlook light. Confirm each mode on Outlook's own
# Appearance radio before capturing its windows. A sheet's desktop-independent image
# may be composited by macOS with its parent; capture the full named parent at native size.
failures=0
if [[ ${REFERENCE_MODE:-anonymous} == direct-imap ]]; then
    launch dark
    bash tooling/outlook/direct-imap.sh "$helper" "$out"
    exit
fi
launch light
for theme in Light Dark; do
    suffix=$(tr '[:upper:]' '[:lower:]' <<< "$theme")
    "$helper" settings >> "$out/probe.txt"
    sleep 1
    "$helper" category Appearance >> "$out/probe.txt"
    "$helper" theme "$theme" >> "$out/probe.txt"
    for category in Appearance Accounts Reading "Message List" Composing Signatures "My Day" Profiles "Notifications & Sounds" Copilot \
                    "Automatic Replies" Junk Rules Viewing "Work Schedule" System; do
        if "$helper" category "$category" >> "$out/probe.txt"; then
            slug=$(tr '[:upper:]' '[:lower:]' <<< "$category" | sed -E 's/[^a-z]+/-/g;s/-$//')
            capture "settings-$slug-$suffix" || failures=$((failures+1))
        else
            "$helper" inspect > "$out/settings-missing-$category-$suffix.json"
        fi
    done
    "$helper" close-settings
    sleep 1
    capture "first-$suffix" Untitled || failures=$((failures+1))
    mkdir "$out/menus-$suffix"
    "$helper" menus "$out/menus-$suffix" > "$out/menu-bar-$suffix.json"
    if ! jq -e '(.menus|length)>0 and all(.menus[]; .opened and ((.capture.visibleLabels // [])|unique|length)>=2)' "$out/menu-bar-$suffix.json" >/dev/null; then
        echo "Some $suffix menu images lacked matching visible menu text. See menu-bar-$suffix.json." >> "$out/probe.txt"
        failures=$((failures+1))
    fi
done
for attempt in 1 2 3; do
    if "$helper" skip >> "$out/probe.txt"; then
        sleep 1
        capture "after-skip-$attempt" || failures=$((failures+1))
    else
        break
    fi
done
if "$helper" escape-setup >> "$out/probe.txt"; then
    capture after-escape Untitled || failures=$((failures+1))
fi
if "$helper" offline >> "$out/probe.txt"; then
    sleep 1
    capture after-work-offline Untitled || failures=$((failures+1))
fi
printf 'Failed required or opened-state captures: %s\n' "$failures" >> "$out/probe.txt"
[[ $failures == 0 ]]
