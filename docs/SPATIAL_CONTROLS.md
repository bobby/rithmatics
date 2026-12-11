# Spatial laboratory controls

Contributes to issues #2, #3 and #15. This is software input/presentation evidence, not a verified headset experience.

Enabling XR moves the existing laboratory panel onto a 0.64 × 1.024 m world-space surface beside the manual slate. The same buttons, tool selector, chalk selector and breach-review controls dispatch existing authoritative commands. Content scrolls vertically when needed; drag the scrollbar. The right index fingertip supplies hover and contact; lifting completes a click. A cyan cursor indicates hover, green indicates pressed, and amber indicates that contact must lift before rearming.

Contact starts within 2 cm of the panel and releases beyond 3.5 cm. Tracking loss, nonfinite positions, nonmonotonic or >150 ms sample gaps, frame changes, >15 cm jumps near the panel, leaving its rectangle while pressed, or moving behind it cancel the press. An interrupted press never becomes a click on reacquisition; lift and retouch deliberately. Focus loss also cancels. Open dropdowns close on interruption. These thresholds and the panel placement are provisional, not measured tracking tolerances or ergonomic recommendations.

Menu capture cancels unfinished chalk before GUI dispatch. Deposited chalk remains spent and no new construction activates. Entering XR cancels prior pointer contact and changes the input-frame identity before moving the arena. Hand input continues during breach review so Return remains reachable; slate input cannot modify the live state while reviewing.

## Iterate without hardware

After rebuilding the extension:

```sh
python3 tools/build.py
godot --path godot -- --spatial-menu-preview
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot
```

The preview uses an isolated in-memory authority, no player journal and no model worker. Mouse rays operate the same surface and controls; ordinary mouse idle time does not count as lost continuous hand tracking. Draw on the slate as usual. It does not initialize an XR runtime.

The strict smoke requires `RITHMATICS_SPATIAL_MENU_OK` in addition to the existing six markers. Synthetic world-space fingertip samples operate actual controls: select a loadout through a dropdown, begin/pause/resume/concede/rematch, cancel a held press across tracking failures, preserve paid chalk, and return from accepted breach review. A camera ray also operates the panel. These tests start after platform joint-to-world conversion.

![Synthetic desktop preview of spatial controls beside the chalk slate](images/spatial-menu-preview.png)

Synthetic desktop capture; no room scan or player data. This demonstrates framing, not headset readability.

## Boundaries and remaining validation

Godot owns the viewport, mesh, GUI events and cursor. The component computes capture before dispatch; the host interrupts chalk first. It never writes domain state directly. Embedded popup menus stay within the viewport. Godot documents the [viewport input methods](https://docs.godotengine.org/en/4.6/classes/class_viewport.html) and [cancelled mouse-button event](https://docs.godotengine.org/en/4.6/classes/class_inputeventmousebutton.html) used here.

No headset is attached. Hand-coordinate conversion, actual tracking availability, physical reach, text readability, scrolling, occlusion, comfort, frame pacing and platform lifecycle require device tests. Automatic planes/anchors, vendor permissions and Android model-worker transport remain separate unfinished work. The original Android packaging reports predate this sidebar. A refreshed package check is recorded below; none proves device launch.

## Validation record

Full locked workspace tests, formatting, clippy, rebuilt seven-marker strict Godot smoke and seven pose scenarios at fast/30/144 FPS pass locally; 16 malformed/missing/authority-rejection pose runs fail closed. Independent client and state/input reviews approved after fixing a lost-focus mouse latch and adding its regression. Hardware tests remain unrun.

Clean source `d25d1cf` produced a 32,015,671-byte generic OpenXR ARM64 debug APK with verified signature, 16 KiB ZIP/ELF alignment and exact extension identity. See the [package report](../fixtures/platforms/android-spatial-openxr-arm64.json). The APK is at `/tmp/rithmatics-spatial-android-clean-2/rithmatics.apk`; min SDK 24, target SDK 36, no requested permissions. This remains a generic package, not an Android XR vendor integration or physical launch test.
