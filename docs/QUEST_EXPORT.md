# Quest debug export experiment

Contributes to #2, #3 and #15. This is a **manifest-only Quest3/3S debug experiment**, using Godot4.7.2's existing OpenXR loader and XRHandTracker path. It is not a verified Quest runtime, store release, passthrough, physical plane/anchor or hardware-input integration. No device is attached.

The generic APK had no Quest hand declarations. Meta's [hand documentation](https://developers.meta.com/vr/documentation/native/android/mobile-hand-tracking/) requires the hand permission/feature before hands enumerate. Its [native manifest guidance](https://developers.meta.com/vr/documentation/native/android/mobile-native-manifest/) distinguishes immersive VR activities and recommends min SDK32/target34. These are declaration requirements, not evidence our game runs. Godot documents its vendor plugin as [optional from4.6](https://docs.godotengine.org/en/4.6/tutorials/xr/deploying_to_android.html); runtime/vendor differences still need testing.

The pinned OpenXR Vendors5.2.1 Meta bundle includes a separately licensed SDK. This experiment does not stage it or any vendor addon. A small owned editor export hook supplies only declarations for the Quest package and debug builds. Its code is excluded from APK assets. Other presets receive no Quest declarations. Godot owns the single OpenXR session; core and deterministic protocol are unchanged.

## Build

Use the existing SDK/NDK, OpenJDK17, official hash-verified4.7.2 templates and dedicated Gradle cache documented in [Android XR export](ANDROID_XR_EXPORT.md):

```sh
JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home \
ANDROID_NDK_HOME=/opt/homebrew/share/android-commandlinetools/ndk/27.0.12077973 \
python3 tools/export_android.py --quest \
  --template /tmp/rithmatics-godot-export-4.7.2/android_debug.apk \
  --android-source /tmp/rithmatics-godot-export-4.7.2/android_source.zip \
  --gradle-cache /tmp/rithmatics-androidxr-gradle-1/gradle-home \
  --output build/quest-lab
```

Output must be fresh. Required tools must already exist; SDK auto-download is disabled. No vendor-addon argument, global editor-setting changes or device installation is needed. `--debug-keystore` can retain a previous development signer; otherwise the helper creates a local ignored debug key outside assets.

The preset is `Quest OpenXR ARM64 experimental`, package `org.rithmatics.questlab`, min SDK32/target34, compatibility renderer. Required hand tracking, Quest3/3S metadata, provisional HIGH hand frequency/V2.0 metadata and an exported immersive launcher are inspected in the actual APK. Permission set is exactly the Quest hand permission and two OpenXR broker permissions. No camera, scene, eye, face, body, location or network permissions are requested. These flags do not prove successful grants, hand enumeration or tracking precision.

Checks include signature,16 KiB native/ZIP alignment, exact game-extension identity, metadata, required-hand feature and VR categories on the exported launcher rather than a hidden activity. The package check rejects an accidentally included OpenXR Vendors addon/native plugin. The engine's generic headtracking declaration remains optional; this is not a store-certification manifest.

The [ADB AI bridge](ANDROID_AI_BRIDGE.md) accepts the explicit Quest package. It is a development host connection; accurate model quality and untethered transport remain open. Manual slate placement remains virtual/session-local.

## Evidence and remaining checks

The clean `7f1d9cd` [Quest package report](../fixtures/platforms/quest-openxr-arm64.json) records the debug APK at `/tmp/rithmatics-quest-clean-4/rithmatics.apk`. All package checks pass with exact direct-child metadata and exact category/action matching; the prior clean Quest debug signer is reused. Four Quest regressions cover required hands, wrong/misplaced metadata, wrong/misplaced/lookalike categories/actions, unexported launchers and accidental vendor inclusion.

Clean `2c47b16` [Android XR regression](../fixtures/platforms/quest-androidxr-regression-arm64.json) and [generic OpenXR regression](../fixtures/platforms/quest-generic-regression-arm64.json) pass. The former has only its original AndroidXR hands/OpenXR permissions; the latter has no requested permissions. Neither receives Quest declarations. All ten packaging regressions and three bridge regressions pass. Rebuilt eleven-marker Godot smoke and seven pose scenarios at fast/30/144 FPS plus16 negative cases pass. Independent reviews approved after correcting misplaced/lookalike declaration checks. ADB currently reports zero attached devices; runtime/hardware tests are unrun.

A headset test must still establish authorized install/launch, Godot/Khronos runtime discovery, permission handling, tracked joint coordinates and dropouts, slate/menu usability, focus/recenter/pause recovery, frame pacing/comfort and bridge behavior. If the installed Quest runtime needs a vendor loader or SDK, record that concrete blocker before changing dependencies. Do not treat a successful export as a playable demo or assume older Oculus devices support these declarations.
