# Outlook for Mac comparison

The inventory in `scenes.jq` describes observable states at 1512 × 949 points in dark mode. The inbox uses a real synthetic mailbox transcribed from the sanitized reference, including its eleven visible rows and the selected conversation. Other states use MailCraft's fixed-time sample. The harness drives the real offscreen egui window through `ui_shot`, checks responses and the final `ui.inspect` state, and compares its PNG with a locally supplied Outlook reference. Controls driven by pointer or keyboard are distinguished from states reached through commands. The inventory includes actions without a runnable scenario. Attachment preview currently requires a native presentation service absent from the sample renderer. It covers selected desktop workflows. The broader product command inventory is in [the parity checklist](../../docs/parity-checklist.md).

## Independently review a browser build

From a graphical Mac with Outlook installed and the local coding-agent CLI configured, build the pushed development revision on GitHub Actions and review its downloaded bundle with one command.

```sh
bash tooling/outlook/review-build.sh --github
```

To review an already unpacked bundle, pass its directory.

```sh
bash tooling/outlook/review-build.sh target/outlook-web/current
```

The launcher starts a private loopback server on an unused port, checks the served WASM digest, and starts a fresh reviewer for that candidate. It prints a private temporary directory containing the build manifest, paired images, and per-scene verdicts. The default review covers Mail, compose, People, Tasks, all six Calendar menu choices and the event editor. Append more scene IDs when a change affects another surface. The command exits unsuccessfully for missing evidence, a visual discrepancy, or an inaccessible reference. Reviewing the demo requires a safe reference mailbox and macOS window capture access. Keep evidence on the Mac. The hosted renderer workflows below exercise command and UI behavior separately.

The [reviewer instructions](reviewer.md) cover desktop window capture, synthetic browser staging, scale calibration, and pointer-based event editing. If the launcher’s reviewer lacks the desktop tools, the hosting chat can assign the completed manifest to a fresh independent reviewer with those tools. Give that reviewer a live private server pinned to the same bundle. If the launcher has exited, restart a loopback server for the immutable bundle, verify its served WASM against the digest in the manifest, and update the manifest URL to that server before reviewing. Keep the two applications under one reviewer’s control during capture.

## Capture MailCraft

Run these commands from the repository root on the build host. The renderer uses the same UI crate as the desktop executable. It excludes native window chrome, host integrations, external services and separate operating-system windows.

```sh
cargo build --locked -p mailcraft-ui-egui --example ui_shot
bash tooling/outlook/check.sh capture "$PWD/target/debug/examples/ui_shot" /tmp/mailcraft-shots
```

The fork's Outlook for Mac verification workflow also publishes `ui-shot-<runner>` with a prebuilt renderer for that runner's CPU. Extract `ui-shot.tgz` and pass the path to `ui_shot` to the capture command. To run just the interaction captures on a hosted Linux machine, dispatch the workflow with the `linux-replay` option.

Append a state ID such as `inbox` to capture a single state. List IDs and actions with `bash tooling/outlook/check.sh list`. Capture requires Bash, jq and shasum. Use a fresh output directory for each run. Each state gets its input script, transcript, diagnostics, process exit code and screenshot when the renderer produces one. The run records the executable hash and the harness checkout revision. Bring the capture directory back from a remote build host as a unit.

## Pair an Outlook reference

Keep references and all comparison outputs outside the repository. Use a reference showing the same state and viewport with safe fictional data. Keep the system's window border, scaling, language, reading direction and content density consistent on both sides. A full dark screenshot at this viewport is 3024 × 1898 pixels.

```sh
mkdir /tmp/outlook-refs
cp tooling/outlook/reference.example.json /tmp/outlook-refs/references.json
ln -s "/absolute/path/to/sanitized/inbox.png" /tmp/outlook-refs/inbox.png
bash tooling/outlook/check.sh report /tmp/mailcraft-shots /tmp/outlook-refs /tmp/mailcraft-report
```

For another matched state add its ID to `references.json` with its actual provenance and place `<id>.png` beside it. The current protocol compares the installed Outlook build 16.115.26111533, dark theme and 2× scale. A cropped support illustration, another build, or another theme can support a manual design observation. Each requires a separate protocol before its pixels can be compared.

Reporting uses jq, FFmpeg and ffprobe. The executable and harness must come from the same checkout. The renderer emits a positive accessibility-tree assertion for visible menu and suggestion labels. Mutation workflows use explicit field readbacks from the synthetic mailbox. Calendar scenarios resolve IDs by title from the fixed-time calendar before each batch. It rechecks each requested action's control reply and requires the expected resulting selection, dialog, module or other state before comparing. The report retains the total inventory count when only one state runs. Open `index.html` to see the paired images, differences and each interaction transcript. Inspect `report.json` for `state_verified`, `paired`, and `identical_rgb`. Each paired state gets an absolute RGB difference image and an RGB peak signal-to-noise ratio in dB. Identical images have infinite PSNR, represented by `identical_rgb: true` and a null dB value. Dimensions must match. The sanitized inbox reference contains presentation details that cannot all coexist in a mailbox, including eleven blue subjects and a total of eight unread messages. Timestamps, avatars and these discrepancies count towards the pixel metric. Inspect the paired images and difference at actual size when deciding which changes to make. For the inbox, `inbox.chrome.json` reports RGB values at four fixed, content-free locations and six horizontal boundary measurements in logical points. The boundaries are the search pill’s left and right limits and the contiguous panel-fill runs at the top and bottom of the message list and reader. Coordinates and scanlines come from the sanitized reference. A missing edge remains null. Matching probes only describe those chrome landmarks; the full-frame comparison includes the complete interface.

A failed action, screenshot write, dimension check or comparison returns a failing report exit code. Missing references and inventory entries that lack automation are reported explicitly. A successful report exit code means its executed checks ran. To gate a particular milestone, assert the specific coverage and results it requires, for example:

```sh
jq -e '.states[] | select(.id == "inbox") | .state_check == "passed" and .visual == "compared"' /tmp/mailcraft-report/report.json
```

For strict pixel verification, run `bash tooling/outlook/check.sh exact /tmp/mailcraft-report inbox`. Omit `inbox` to require every inventoried state. This command reports missing states, missing references and differing frames, and exits nonzero until every required state passes its behavior check and matches its reference in every RGB pixel. Seed the same synthetic messages on both sides when comparing mailbox content.

Run `bash tooling/outlook/sanity.sh` to exercise identical pixels, a visible difference, a missing reference, a wrong-state transcript, changed message-body pixels and shifted search geometry with generated fixtures. These checks cover the comparison harness itself. Product evidence comes from captures of the actual MailCraft binary and verified Outlook reference frames.

## Native macOS window smoke check

On a graphical macOS CI runner, build the desktop application and its control CLI, then launch the check with a fresh evidence directory.

```sh
cargo build --locked -p mailcraft -p mailcraft-cli
bash tooling/outlook/native-mac.sh "$PWD/target/debug/mailcraft" "$PWD/target/debug/mailcraft-cli" "$PWD/native-mac-evidence"
```

The check imports `native-preview.eml` into a fresh copy of the synthetic sample through `mailcraft-cli run`. It opens the saved mailbox in the real desktop process with a private temporary home and preview enabled. Its official MCP bridge authenticates the loopback connection. The test selects a sample message, opens the fixture's attachment, confirms the preview warning, visits Calendar, People and Tasks, and opens a composer with the keyboard.

The native PDF host runs the universal `pdfcraft-cli` binary from the pinned [PdfCraft v0.23.2 release](https://github.com/storytold/pdfcraft/releases/tag/v0.23.2). The script checks the archive's SHA-256 before extracting that executable. The fixture PDF contains a blue rectangle, an orange inset and white paper. The test reads the image bounds from the UI, checks all three colors in the native framebuffer and records the samples in `attachment-page.json`. This check exercises the PDF path. The offscreen inventory continues to report native preview separately.

`native.json` records successful interaction checks, individual OS-window capture results and the stage at which a run stopped. Inbox, attachment preview, Calendar and compose each produce a framebuffer PNG. A successful OS capture adds a separate `.window.png` with its title bar. Each attempted capture writes a `.windows.json` result, including when Screen Recording permission is unavailable. Publish the evidence directory on failure to retain any completed checks and diagnostic logs. The interactive phase has a 240-second deadline after the helper download, observer build and mailbox preparation. Cleanup terminates the child application and removes the private profile.

### Capturing a decorated macOS window

Both hosted macOS checks use the same Swift observer to capture a visible window. The caller supplies the running application's PID, a fresh PNG path and optionally the expected outer dimensions in logical points. The `--window-id` option targets an observed secondary window such as Settings.

```sh
swiftc tooling/outlook/reference-window.swift -o "$RUNNER_TEMP/reference-window"
"$RUNNER_TEMP/reference-window" capture --pid "$app_pid" --output "$out/inbox-window.png" \
    > "$out/inbox-window.json"
```

The observer uses the public WindowServer window list and macOS `screencapture -l`. It includes the native title bar and excludes the drop shadow. When several windows match, it uses the accessibility main window if available or reports ambiguity. Pass both `--width` and `--height` to enforce a particular size. The JSON records the owner PID, WindowServer ID, bounds in points, display backing scale, decoded pixel dimensions and sampled color count.

A frame receives its final filename after the observer verifies ownership, stable bounds, pixel dimensions and visible image content. Missing Screen Recording access returns exit code 3 and a JSON reason. Other capture failures return a nonzero exit code and a JSON reason. The observer never requests permission or overwrites an existing PNG.

The renderer and framebuffer captures document app content. For a decorated-window comparison, select two successful OS-window captures at matching outer dimensions and display scale. Keep their per-window JSON with the comparisons.

Compare native Settings windows and menu structure with `ruby tooling/outlook/native-report.rb OUTLOOK_CAPTURE MAILCRAFT_CAPTURE NEW_REPORT_DIR`. The two capture directories come from the reference and native Mac workflows. The report pairs each captured Outlook Settings page by appearance, title, size and scale. For equal geometry it compares RGB pixels across the entire window, including decorations, and saves each difference image. Each menu entry includes its recorded hierarchy, order, enabled state and shortcuts. The candidate menu inventory comes from the dark Settings pass. Account contents and OS menu items can differ between machines.
