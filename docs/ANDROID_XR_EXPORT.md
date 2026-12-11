# Android XR Gradle package

Contributes to #2, #3 and #15. This is a target-specific package path, not a verified Aura/headset port. No device is attached; runtime loading, permission grants, tracking, frame pacing and comfort remain untested.

The **Android XR ARM64 experimental** preset uses Gradle, OpenXR startup, OpenXR Vendors5.2.1's AndroidXR plugin, min SDK34/target36 and required hand tracking. Other vendor plugins are disabled. It has a separate app identity, `org.rithmatics.androidxrlab`. Mobile rendering is selected only for this target, following [Google's Godot setup](https://developer.android.com/develop/xr/godot/setup). Desktop and generic OpenXR presets retain their renderer.

[Google's integration guide](https://developer.android.com/develop/xr/godot/add-support) requires Godot4.6.2+ and OpenXR Vendors5.1+ with Gradle/vendor export enabled. We pin Godot4.7.2 and addon5.2.1 rather than assuming arbitrary releases interoperate. The addon is downloaded separately and SHA256-checked against the official release digest. Only its AndroidXR debug AAR, common ARM64 GDExtension, host exporter and associated notices are staged; no Meta/Pico/MagicLeap/Lynx AAR or loader is copied. The addon wrapper is MIT; the selected AndroidXR component's notice is Apache2.0. The [MIT notice](third_party/godot-openxr-vendors-LICENSE) is retained and both notices enter staging.

## Build

Use the existing SDK/platform36, build-tools36.1.0, an installed OpenJDK17, and the already pinned Android templates/source zip. Rust native compilation continues to use NDK27.0.12077973; the vendor AAR is prebuilt. Godot's template uses Gradle8.11.1, whose distribution checksum is pinned in staged wrapper properties. Public Maven/Gradle build dependencies may be fetched; templates/addons are never acquired by the exporter.

```sh
JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home \
ANDROID_NDK_HOME=/opt/homebrew/share/android-commandlinetools/ndk/27.0.12077973 \
python3 tools/export_android.py --androidxr \
  --template /tmp/rithmatics-godot-export-4.7.2/android_debug.apk \
  --android-source /tmp/rithmatics-godot-export-4.7.2/android_source.zip \
  --vendors-addon /tmp/rithmatics-openxr-vendors-5.2.1/addon.zip \
  --output build/androidxr-lab
```

Output must be fresh. Set `ANDROID_HOME` and `JAVA_HOME`, and keep Godot's existing SDK/Java editor settings configured as described in [base Android export](ANDROID_EXPORT.md). The staged `org.gradle.java.home` selects the requested Gradle JDK without rewriting global editor settings. GraalVM21.0.2 failed Android36's JDK-image transform in this session; the installed OpenJDK17 path completed compilation. `--gradle-cache PATH` can reuse a dedicated build cache; otherwise it stays in the new output directory. Source template, addon files, signing identity and logs remain local. SDK auto-download is disabled; required SDK tools must already be installed.

## Permissions and package checks

The target enables hand interaction plus the mesh/aim OpenXR extensions recommended by Google. It disables unused eye-gaze/eye-foveation access. Export accepts exactly HAND_TRACKING and the two OpenXR broker permissions, rejecting accidental eye/scene/camera/location/network permissions. The upstream AndroidXR plugin requests declared permissions at runtime when its automatic-permission setting is enabled. [Android XR hand poses require HAND_TRACKING permission](https://developer.android.com/develop/xr/permissions); manifest presence is not a successful runtime grant. Denial leaves input unavailable and local training uses its existing interruption/pause behavior. Native permission prompt/recovery behavior remains untested.

The exporter checks SDK/app identity, signature, 16 KiB ZIP/native ELF alignment and the exact game extension. AndroidXR checks additionally require the native plugin to match the selected AAR's JNI binary, the Java plugin class, plugin manifest metadata, immersive startup property, OpenXR and hand-tracking declarations. The addon common native binary and its AndroidXR AAR binary differ; validation uses the actual selected AAR rather than substituting the generic hash.

The new preset does not supply physical planes/anchors, guarantee vendor hand joint coordinates or connect the Android client to the desktop AI worker. Android XR's OpenXR emulator limitation still applies. Quest needs its own explicitly scoped vendor path; this package is not evidence for Quest runtime support or a complete first playable demo.

## Recorded package evidence

Clean `d4f4030` produced the [Android XR report](../fixtures/platforms/androidxr-gradle-arm64.json): a 91,969,180-byte APK at `/tmp/rithmatics-androidxr-gradle-clean-4/rithmatics.apk`. Min SDK34/target36, exact selected JNI and game-extension identity, plugin Java/manifest entries, exported notices, signature and all ARM64 ELF/ZIP 16 KiB checks pass. Its only permissions are HAND_TRACKING and the two OpenXR broker permissions. The APK SHA256 is retained in the report.

The [generic OpenXR regression](../fixtures/platforms/android-openxr-regression-v2.json) from clean `d1efaba` also passes; it stages no vendor addon. Three AndroidXR staging/package regressions and three existing package regressions pass, as do formatting, rebuilt ten-marker native Godot smoke and seven pose scenarios at fast/30/144 FPS plus 16 fail-closed cases. Both independent reviews approved the integration and subsequent notice gate. ADB lists no attached devices, so hardware/runtime tests remain unrun. The dedicated Gradle daemons were stopped after the build.
