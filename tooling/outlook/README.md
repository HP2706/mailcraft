# Outlook for Mac comparison

The inventory in `scenes.jq` describes observable states at 1512 × 949 points in dark mode. The inbox uses a real synthetic mailbox transcribed from the sanitized reference, including its eleven visible rows and the selected conversation. Other states use MailCraft's fixed-time sample. The harness drives the real offscreen egui window through `ui_shot`, checks responses and the final `ui.inspect` state, and compares its PNG with a locally supplied Outlook reference. Controls driven by pointer or keyboard are distinguished from states reached through commands. The inventory includes actions without a runnable scenario. Attachment preview currently requires a native presentation service absent from the sample renderer. It covers selected desktop workflows. The broader product command inventory is in [the parity checklist](../../docs/parity-checklist.md).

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

The check starts the real MailCraft process with its synthetic sample, preferences disabled and a private temporary home. Its official MCP bridge authenticates the loopback connection with the application's challenge. The test selects a sample message, verifies its attachment controls, switches through Calendar, People and Tasks, and opens a composer with the keyboard. It checks the resulting window state and saves inbox, calendar and compose frames returned by the native renderer. These captures cover the application framebuffer. OS title-bar decorations and permission prompts lie outside it.

`native.json` lists successful checks and the stage at which a run stopped. The operation has a 100-second deadline and terminates its child process on success, failure and interruption. Publish the evidence directory even if the check fails. Native image/PDF content preview needs a separate PhotoCraft or PdfCraft helper. This build exercises the attachment controls and records content preview as unexercised.
