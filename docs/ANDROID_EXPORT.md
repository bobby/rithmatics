# Android package laboratory

This addresses the packaging portion of issues #2, #3 and #15. It does not establish a playable Quest/Aura build. There is no device attached to this development session; install, launch, XR tracking, permissions, suspend/resume, frame pacing and comfort are untested.

Three checked-in presets use the same scene and pure Rust rules:

- **Android ARM64 laboratory:** ordinary Android window/pointer experiment, package `org.rithmatics.laboratory`.
- **Generic OpenXR ARM64 experimental:** OpenXR export/startup mode, package `org.rithmatics.openxrlab`. This is a generic engine-package experiment, not a vendor-specific Quest or Android XR preset. The project reuses Godot's existing XR session if initialized; it never opens a competing raw session.

- **Quest OpenXR ARM64 experimental:** manifest-only Gradle experiment for Quest3/3S using Godot's existing OpenXR support, min SDK32/target34, required hands and Quest launcher metadata. No Meta SDK/addon is staged. See [Quest experiment](QUEST_EXPORT.md); runtime remains unverified.

- **Android XR ARM64 experimental:** vendor-specific Gradle export, min SDK34/target36 and the pinned AndroidXR plugin. See [Android XR build](ANDROID_XR_EXPORT.md) for required existing inputs and unverified runtime scope.

The OpenXR feature override enables startup initialization in the XR exports. Desktop exports retain their normal default. The current client includes [spatial menu interaction](SPATIAL_CONTROLS.md); the Android XR Gradle path adds vendor manifest/hand-permission integration while the generic presets do not. Debug Android builds can use the credential-free [ADB development bridge](ANDROID_AI_BRIDGE.md) to reach the separate host worker. Untethered transport remains open; the scripted baseline and unavailable-worker fallback remain available.

## Existing tool setup

Pinned/tested local tuple: Godot 4.7.2, gdext 0.5.6/API 4.6, Rust 1.99.0, cargo-ndk 4.1.2, NDK 27.0.12077973, Android build-tools 35.0.0 (verification) and Java 21.0.2. Godot's existing editor settings selected build-tools 34.0.0 for export. The official prebuilt template supplies min SDK 24 and target SDK 36; this export method cannot override them. Godot recommends JDK 17 and also supports higher versions ([Android export guide](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html)).

Set `ANDROID_HOME`, `ANDROID_NDK_HOME` and `JAVA_HOME` to installed tools; set the Java/Android SDK paths in Godot's editor settings too. The helper reads those existing settings and does not overwrite them or install tooling. It requires the Rust `aarch64-linux-android` target and `cargo-ndk`.

Use the official 4.7.2 export archive and verify its published SHA512 before extracting `templates/android_debug.apk`. [Retained provenance](../fixtures/platforms/godot-4.7.2-android-templates.json) pins the archive and extracted Android files. The helper checks the exact debug-template SHA256, rather than accepting an arbitrary APK. In this session the verified templates are under `/tmp/rithmatics-godot-export-4.7.2`; they are not installed into the user's Godot template directory or committed.

```sh
export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
# Set JAVA_HOME to your existing JDK installation.
python3 tools/export_android.py \
  --template /tmp/rithmatics-godot-export-4.7.2/android_debug.apk \
  --output build/android-lab
# Generic OpenXR packaging experiment, separate app/save identity:
python3 tools/export_android.py --xr \
  --template /tmp/rithmatics-godot-export-4.7.2/android_debug.apk \
  --output build/android-openxr
```

Each output directory must be new. The helper builds the host extension and optimized ARM64 extension, stages the project, imports and exports with matching templates, and records logs plus `report.json`. Partial files/logs remain on failure; only `RITHMATICS_ANDROID_EXPORT_OK` means every package check passed. It rejects logged Godot errors even when the process exits zero. The required original project icon and ETC2/ASTC import setting avoid reproduced export failures.

The stage excludes editor caches, vendor build folders, source export credentials and common private env/key files. API credentials are not needed or passed to Godot. By default a new local debug signing key is generated outside staged assets with 0600 permissions; it is not a release/distribution identity. Pass `--debug-keystore /absolute/existing/debug.keystore` to retain a previous development signing identity for updates. It must remain outside the source Godot project and use the standard android debug alias/password; the helper neither copies nor changes it. Build output and keys remain ignored. The process is repeatable; APK bytes/signatures are not claimed deterministic because keys/timestamps differ.

## Package checks

The export helper verifies:

- The APK contains the just-built extension byte-for-byte, manifest and Android entry point; native libraries are ARM64 only.
- Every packaged ELF library has 16 KiB-compatible load segments. Android native builds add the linker alignment flag; this changes packaging, not domain rules.
- Android `apksigner verify` succeeds and `zipalign -c -P 16` verifies package alignment.
- Package identity and SDK values are recorded; checked camera/location/network/storage permissions are absent.
- Common env/key and foreign native artifacts are absent. Python regressions cover malformed ELF, wrong ABI/alignment, mismatched binaries, private files and zero-exit logged errors.

These are static package checks, not runtime or hardware evidence. Device install is an explicit next step, e.g. `adb install -r build/android-lab/rithmatics.apk` on an authorized test device. The helper itself neither installs nor launches an app.

## Target-specific remaining work

Godot 4.6+ can export generic OpenXR APKs without the vendors plugin on many devices; vendor features still need their integration ([Godot Android XR deployment guide](https://docs.godotengine.org/en/4.6/tutorials/xr/deploying_to_android.html)). A built generic package does not prove Meta Quest hand tracking, passthrough or stable anchors.

For Android XR, Google's current instructions require Godot 4.6.2+, OpenXR Vendors 5.1+, a Gradle export with the AndroidXR plugin enabled, and min SDK 34 ([Android XR Godot integration](https://developer.android.com/develop/xr/godot/add-support)). Those settings/dependencies remain absent from the generic preset. A separate [Android XR Gradle preset](ANDROID_XR_EXPORT.md) now stages the pinned plugin; Aura/Android XR device support remains unverified. Google's [OpenXR guide](https://developer.android.com/develop/xr/openxr) also states that the Android XR emulator does not support OpenXR apps. It cannot substitute for the missing headset tests.

No platform issue or release criterion is closed merely because these APKs package successfully. Full model-driven rivalry, physical spatial-UI/input validation and device evidence remain required.


## Recorded local package evidence

Clean source `040591e` produced the [ordinary-window report](../fixtures/platforms/android-flat-arm64.json) and [generic OpenXR report](../fixtures/platforms/android-openxr-arm64.json). Each APK is 32,015,512 bytes and passes signature, ZIP alignment, ARM64 ELF/load alignment and exact extension checks. Manifests report min SDK 24, target SDK 36 and no requested permissions. The recorded startup blob distinguishes the OpenXR mode; this is still package inspection, not a session test. APKs remain under `/tmp/rithmatics-android-flat-clean-2/rithmatics.apk` and `/tmp/rithmatics-android-xr-clean-2/rithmatics.apk` for local inspection.

All 140 Rust tests, formatting/clippy, three Python package regressions, rebuilt six-marker native smoke and pose replay pass locally. Independent packaging and engine/build reviews approved after fixing repeated XR activation: auto-start followed by another Enable XR action now adds no duplicate rig. Hardware/device tests remain unrun. Combat rules were unchanged by export work.
