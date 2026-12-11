# Hardware-free validation

Use the headless core and native Godot laboratory for frequent iteration. Use a simulator to exercise an XR runtime; physical tracking quality remains a separate device gate. These paths do not establish Quest/Aura support by themselves.

## Current paths

```sh
cargo test --workspace --locked
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot

# Visual playback; does not touch your normal save and leaves the replay window open:
godot --path godot -- --pose-replay="$PWD/fixtures/poses/circle.json"
# Add --capture=/tmp/rithmatics-pose.png to save the final viewport and exit (requires display/GPU).
```

Close other Godot instances before rebuilding the loaded extension. Replay starts with an isolated in-memory training authority, disables controls and model jobs, and never opens the player's journal. A cyan sphere shows the normalized fingertip; the regular preview, accepted deposition and defense show the interpretation. The window remains open after visual playback. `--pose-replay-fast` processes all samples and exits; `--pose-replay-exit` exits after paced playback. Missing/invalid traces and failed expectations exit nonzero. The Python runner also rejects Godot script/native errors and missing completion markers.

The regression runner checks a circle, dropout, frame change, timestamp gap, stale sample, small synthetic jitter and an unterminated recording. It compares the full final presentation snapshot between fast processing and 30/144 FPS playback. Checks include chalk spending before completion, no activation across an interruption, no unclosed contact after EOF, and fail-closed malformed/missing inputs. This is local rendering-cadence evidence, not cross-platform bit identity or a sensor-quality measurement.

## Trace format 1

Fixtures are JSON with `version: 1`, `space: "arena-local-meters"` and a nonempty `samples` array. Files are limited to 8 MiB and 100,000 samples. The checked-in circle is synthetic, not player/room data.

Each sample has:

| Field | Meaning |
| --- | --- |
| `at_us` | Strictly increasing relative playback time, integer microseconds |
| `time_us` | Normalized sample timestamp, integer microseconds; may deliberately be stale or discontinuous |
| `frame_id` | Coordinate-frame identity; change it to simulate tracking-origin discontinuity |
| `position` | `[x,y,z]` in the arena's local meters, +Y up, -Z forward, +X right |
| `tracked`, `engaged` | Boolean tracking validity and chalk engagement |
| `expect` | Optional checkpoint: `defense`, `pending` booleans, `chalk_min`, `chalk_max`, `last_stroke_points` nonnegative integers |

Numeric time/ID fields are bounded to 0–3,600,000,000, and coordinates to ±10 m. Normalize a real recording's timestamps relative to its start before importing. The fixed tabletop is at arena-local Y=0 with tangents +X/-Z. The near circle marker is surface coordinate `(0,-0.75)`, hence fingertip position `(0,0,0.75)`. This path begins after native-hand/anchor-to-arena conversion: it does not test that conversion, stereo head poses or automatic plane discovery.

Samples enter the same `RithmaticsGame.finger_sample` → `FingerDrawing` → scene contact handling → streamed authority path as tracked hands. Replay batches deposition at input-time boundaries (50 ms) rather than the machine's frame cadence, so a slow display does not alter its accepted command partition. Expectations run immediately after each sample. At EOF any remaining contact is canceled, retaining paid chalk without activating magic; EOF is not an invented successful lift. For activation, include an explicit tracked disengaged sample within the tracking timeout. Tools are fixed to Circle in this first harness; other tool/encounter traces remain future work.

## Simulator candidates, checked 2026-12-10

- **Meta XR Simulator:** the first candidate for the Godot OpenXR path on Apple Silicon. [Meta's native overview](https://developers.meta.com/vr/documentation/native/xrsim-intro/) describes a desktop OpenXR runtime; [Godot documents simulator integration](https://godotengine.org/article/godot-4-3-a-shared-effort/). Installation, renderer/runtime compatibility and supported hand/spatial features have **not been verified for this project**. The normal scene currently defaults to GL Compatibility with OpenXR disabled; do not interpret native smoke as a successful simulated XR session. Keep simulator setup separate from replay, and do not start a second raw XR session alongside Godot.
- **Android XR Emulator:** **not suitable for this game's immersive path**. [Google explicitly excludes Godot and OpenXR apps](https://developer.android.com/develop/xr/jetpack-xr-sdk/run/create-avds/xr-headsets-glasses). An Android native library build is also not an APK/export/runtime test.

Physical devices are still required for fingertip noise and drawing error, real dropout frequency, tracking-to-display latency, anchors/relocalization, comfort, thermal behavior and device-specific capabilities. Keep those requirements open in the milestone. Any real pose diagnostics need explicit collection/retention controls; do not include raw cameras, room meshes or player identifiers in fixtures.
