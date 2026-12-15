# Local Apple Silicon demo package

This advances the desktop artifact portion of [#15](https://github.com/bobby/rithmatics/issues/15), tracked in [#83](https://github.com/bobby/rithmatics/issues/83). It does not complete the Quest/Aura or live-rival quality gates. Artifacts remain local; no GitHub release or notarization service is invoked.

## Play without a toolchain

Extract the ZIP and open **Rithmatics Local Demo / Rithmatics.app**. Fresh builds embed the engine, Rust extension and model worker inside the app, so moving the `.app` alone works. Opening it starts the worker and enables model tactics plus accepted-history post-duel conversation; no separate worker terminal is required. Older recorded artifacts below retain their original startup behavior.

One-time private settings live at:

```text
~/Library/Application Support/Rithmatics Local Demo/models.json
```

For the default Snap/Savant hosted profile, the file contains `{"SUBQ_API_KEY":"your-key"}` and must have mode `600`. On this checkout, `python3 tools/configure_macos_models.py --from-env .env` copies only that key and refuses to overwrite existing settings. The app and ZIP never contain credentials. Explicit alternative provider fields use the README's configuration names as JSON strings; omit SUBQ_API_KEY for other providers. Custom local servers must already be running; the hosted default needs none.

The app shows worker startup, setup errors, exhausted limits and failure, with **Reconnect AI** and scripted play available. It owns the child process and stops it on exit. Parent death prevents further provider attempts; an in-flight orphaned HTTP request is bounded by the existing timeout. Limits remain 24 physical attempts/save spool, two attempts/job and one hour/session. Reconnect does not reset the durable budget. Worker readiness means valid configuration and spool ownership, not a completed provider health/inference request.

Ordinary turn-based saves use `training-history-v1.json` with sibling `.history/` and `.ai/` directories in that same user profile. Explicit `--legacy-realtime`, `--rival-conversation` and `--campaign-dialogue` retain `demo-history-v2.json`; the managed worker follows the selected save. Existing progression is not migrated. Development-project saves remain separate; moving/updating the app does not move either profile. No saves, private settings or results ship in the ZIP.

The app's normal training profile supports v16 accepted-history reflection after an outcome. Explicit conversation flags still select their preserved real-time profiles. Generation/review remain experimental. No model warmup runs at launch, but accepted pending jobs can resume. Actual gameplay requests can incur charges; previous research allowances stay closed.

This is **Apple Silicon only**, ad-hoc signed and **not notarized**. It is a local development artifact, not an App Store/distribution build. Godot documents the distinction between local ad-hoc signing and notarized distribution in its [macOS export guide](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_macos.html).

## Build and validate

Prerequisites: this Mac's pinned Rust1.99.0, Godot4.7.2, Python3, Xcode command-line tools, and the verified official `macos.zip` export template. No Android SDK, headset, developer certificate or account is required.

The existing official export archive is pinned in [template provenance](../fixtures/platforms/godot-4.7.2-android-templates.json). Verify its SHA512 before extracting `templates/macos.zip`; the exporter additionally checks the Mac template's SHA256 `88df5e2e6fee99088699be66e6d42e4da4fb0c5619d054297d755a49558a4792`. On this checkout it is already extracted at the path below.

```sh
python3 tools/export_macos.py \
  --template /tmp/rithmatics-godot-export-4.7.2/macos.zip \
  --output build/exports/macos-model-demo \
  --rendered-walkthrough
```

Each output directory must be new. Partial logs/artifacts remain on failure. `RITHMATICS_MACOS_EXPORT_OK` means all selected checks completed. Omit `--rendered-walkthrough` for headless checks only; the recorded acceptance build includes the rendered check. Its window runs a synthetic isolated scenario and closes automatically.

The helper builds optimized ARM64 engine/worker artifacts using explicit Cargo target metadata, independently of ambient target/output-directory defaults. It does not overwrite the development project's loaded extension. The app uses a **debug Godot template**, retaining the assertions required by its native development smoke; Rust is optimized. This is not a production performance claim.

Godot4.7.2's official template includes universal executables, while its exporter requests a named ARM64 executable for an ARM64 preset. The helper extracts the official debug binary's ARM64 slice using `lipo` and records the derived template hash. No engine source compilation or unverified replacement binary is used. The [pinned exporter source](https://github.com/godotengine/godot/blob/4.7.2-stable/platform/macos/export/export_plugin.cpp) and [architecture options](https://docs.godotengine.org/en/stable/classes/class_editorexportplatformmacos.html#class-editorexportplatformmacos-property-binary-format-architecture) explain that selection.

The worker is signed inside `Contents/Helpers`; the outer app is then re-signed and verified after embedding it. Package checks relocate the app alone and exercise owned-worker startup, duplicate rejection, three mock HTTP requests, reconnect and shutdown.

Staging copies declared game resources and tracked scripts only, a Mac-only extension descriptor, and an isolated package entry. Android presets/plugins are unchanged. `.env*`, export credentials, saves, journals, downloaded source diagrams, user plugins, foreign binaries and editor caches are outside the stage. Provider/signing variables and dynamic-loader overrides are removed from child environments. Signing uses the local `-` ad-hoc identity and no notarization; it never imports a certificate or purchases service access.

`BUILD_INFO.json` beside the app records source/toolchain/template/binary hashes. A smaller source manifest is embedded in the signed resource pack so moving the app alone retains its source identity. Godot and declared Rust dependency notices accompany the package; this tool does not assign a license to the project's own code.

## Actual artifact checks

- Both engine and extension must be thin ARM64 Mach-O. File-backed code/data section hashes match the derived official template and the built extension; signing may change load-command/signature bytes, so full signed hashes are recorded separately. The extension's install ID is normalized before signing.
- Only system runtime dependencies are accepted. App/worker ad-hoc signatures, executable permissions, bundle identity and ZIP extraction identity are checked. No Homebrew/Rust/editor installation is needed to run the payload.
- The packaged app reports its own embedded resource list and separate data profile. Diagnostic entry points avoid the editor-only `--script` flag, which official exported templates disable.
- The **relocated extracted app**, from an unrelated working directory and without `--path`, runs the full native synthetic smoke. Current exports require ordinary progression, v15 campaign dialogue and v16 reflection/rematch to restore exactly in three fresh exported processes, without rewriting journal bytes. Historical package receipts retain their original checks. Missing restore paths fail instead of creating a fresh save.
- The packaged worker runs once against an empty local spool with placeholder loopback configuration; it creates no job, result or budget reservation and makes no provider call.
- With rendered validation, all16 walkthrough checkpoints and captured frames are checked; the ordinary package save's hash must remain unchanged throughout validation.

Portable regressions (`python3 tools/test_macos_package.py`) cover native-header/section corruption, signature-independent payload identity, tracked-resource staging, symlink/private-file exclusions and environment filtering. Linux CI runs these tests and the normal Rust/native checks, not the Mac exporter/signature tools. Actual Mac acceptance evidence and known limits are recorded with the PR. Intel Macs, other OS versions, copied/downloaded Gatekeeper behavior, untethered model transport and headset play remain unverified. None of this establishes live dialogue truth or physical tracking quality.

## Recorded local artifact

Clean `d1b21a6` builds the [retained acceptance receipt](../fixtures/platforms/macos-local-demo-v1.json). Local ZIP: `build/exports/macos-clean-d1b21a6/rithmatics-0.1.0-d1b21a6-macos-arm64.zip` (33,018,520 bytes). Extracted runnable app: `build/exports/macos-clean-d1b21a6/relocated/Rithmatics Local Demo/Rithmatics.app`. The artifact's SHA256, embedded engine/extension/worker hashes, official/derived template hashes and source/driver/preset identities are in the receipt. It adds same-host toolchain versions to the unaltered execution report's hash; it is not a claim of bit-identical rebuilds.

Actual validation: macOS26.7.3, Apple M3 Pro, Godot4.7.2 and pinned Rust1.99.0. Both exported restore cases match exact snapshots without changing save bytes, missing restore is refused, the empty packaged worker consumes no attempt, the ordinary package save remains unchanged, and all16 rendered walkthrough stages/frames pass. A rendered repair frame was inspected directly. Four portable Mac regressions and all10 existing Android/AndroidXR/Quest packaging tests pass; Rust gameplay is unchanged. Two independent reviews found no blockers, including five additional malformed-diagnostic rejection checks against the actual clean app. No provider calls, public release or device testing occurred. CI status is tracked on PR #84.

## Recorded rival-conversation artifact

Clean source `157aa41` produces the current opt-in [v16 conversation](RIVAL_CONVERSATION.md) app/worker, retained in the [artifact receipt](../fixtures/platforms/macos-rival-conversation-v1.json). ZIP: `build/exports/macos-rival-conversation-157aa41/rithmatics-0.1.0-157aa41-macos-arm64.zip` (33,064,886 bytes), SHA256 `17001b009aff886e23cdf3c633e05a1152251e9344fc3a234f917fe3fac71ec0`.

Extract it, close earlier game instances, and run from the extracted folder for reflection/rematch mode:

```sh
./Rithmatics.app/Contents/MacOS/'Rithmatics Local Demo' --xr-mode off -- --rival-conversation
```

Finder launch retains the ordinary default profile. Configure the optional separate worker using `MODEL_WORKER.txt` only if you intend provider use; no model is started by the app. Save profile/locations are unchanged. Older apps cannot read saves after new command variants are recorded; keep the save and `.history/` together.

The relocated extracted app passes code/signature/dependency checks, all three exact fresh-process restores (ordinary progression, v15 campaign, v16 conversation), empty-worker startup with zero calls, missing-restore refusal and unchanged ordinary-save checks. All 16 scripted rendered walkthrough stages pass; one exported repair frame was inspected directly. The walkthrough does not show live-model conversation. The new weak-arc redraw regression independently rejects stale conversation reviews. The app remains Apple Silicon/ad-hoc/non-notarized, with a debug Godot runtime and optimized Rust; hosted semantic quality, actual native provider sessions and XR hardware remain unverified. The older `d1b21a6` receipt/artifact is unchanged.
