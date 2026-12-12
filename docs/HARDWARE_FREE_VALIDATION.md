# Hardware-free validation

Use the headless core and native Godot laboratory for frequent iteration. Use a simulator to exercise an XR runtime; physical tracking quality remains a separate device gate. These paths do not establish Quest/Aura support by themselves.

## Current paths

```sh
cargo test --workspace --locked
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot
python3 tools/test_combat_pose_replay.py /opt/homebrew/bin/godot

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

Samples enter the same `RithmaticsGame.finger_sample` → `FingerDrawing` → scene contact handling → streamed authority path as tracked hands. Replay batches deposition at input-time boundaries (50 ms) rather than the machine's frame cadence, so a slow display does not alter its accepted command partition. Expectations run immediately after each sample. At EOF any remaining contact is canceled, retaining paid chalk without activating magic; EOF is not an invented successful lift. For activation, include an explicit tracked disengaged sample within the tracking timeout. Version 1 remains fixed to Circle; opt-in version 2 adds the combat controls below.

## Synthetic combat traces (format2)

`tools/test_combat_pose_replay.py` generates four isolated version 2 traces and compares both their complete final snapshots and checkpoint metrics across fast/30/144 FPS playback. Round/saw waves deal 3/4 local damage, a dropped saw contact stays paid but launches nothing before a successful new contact, scouts obey Hold/Attack and bite a circle, and retracing an actually damaged defense adds material without clearing damage. Chalk assertions distinguish paid drawings from free time advancement/orders. These are fingertip/authority integration checks, not measured physical input or hosted rival behavior.

Format 2 retains every version 1 sample field and input-time deposition rule. A **separate disengaged sample after contact has already ended** may additionally contain:

| Field | Accepted value / effect |
| --- | --- |
| `tool` | `circle`, `brace`, `repair`, `round`, `saw`, `scout`; must be available in the current authority state |
| `action` | `begin`, `pause`, `resume`, `refill`, `scouts_attack`, `scouts_hold`; ordinary authoritative validation applies |
| `ticks` | Integer 1–120 passed to the native authority; rendering time never advances combat |
| `rival_turn` | Boolean; when true, invokes the existing scripted scheduler once after explicit tick advancement |

Controls run in tool/action/ticks/rival-turn order, before the sample enters the finger pipeline. They cannot finish/cancel a live contact on the trace's behalf. Unsupported actions (including model requests), unknown fields, mid-contact controls and failed authoritative commands stop replay with nonzero status. The whole file is schema-checked before playback; limits remain 8 MiB/100,000 samples/one hour of input timestamps, plus 1,024 control fields and 36,000 requested combat ticks. Replay uses an in-memory authority with no AI spool: it neither opens player saves nor invokes providers. EOF still cancels unfinished contact while retaining its deposited chalk.

Version 2 also accepts `expect` checks for `phase`, `paused`, `tick`, `scouts`, `projectiles`, `next_projectile_id` and nonnegative `player_damage_min/max`, `rival_damage_min/max`, `player_material_min/max`. Damage/material values sum the respective 48 local arcs; final snapshots retain individual arcs. Checkpoints are emitted for samples with expectations; their metrics include chalk, the summed fields, scout positions and each actually damaged player arc's index/damage/material. Tests compare held positions and require material growth on the specific damaged arc. Comparisons are exact on this pinned native build. Historical version 1 output and interpretation remain unchanged. The runner additionally rejects malformed/unsafe controls, disallowed version 1 controls and control/tick-budget overflow.

## Simulator candidates, checked 2026-12-10

- **Meta XR Simulator:** the first candidate for the Godot OpenXR path on Apple Silicon. [Meta's native overview](https://developers.meta.com/vr/documentation/native/xrsim-intro/) describes a desktop OpenXR runtime; [Godot documents simulator integration](https://godotengine.org/article/godot-4-3-a-shared-effort/). Installation, renderer/runtime compatibility and supported hand/spatial features have **not been verified for this project**. The normal scene currently defaults to GL Compatibility with OpenXR disabled; do not interpret native smoke as a successful simulated XR session. Keep simulator setup separate from replay, and do not start a second raw XR session alongside Godot.
- **Android XR Emulator:** **not suitable for this game's immersive path**. [Google explicitly excludes Godot and OpenXR apps](https://developer.android.com/develop/xr/jetpack-xr-sdk/run/create-avds/xr-headsets-glasses). An Android native library build is also not an APK/export/runtime test.

Physical devices are still required for fingertip noise and drawing error, real dropout frequency, tracking-to-display latency, anchors/relocalization, comfort, thermal behavior and device-specific capabilities. Keep those requirements open in the milestone. Any real pose diagnostics need explicit collection/retention controls; do not include raw cameras, room meshes or player identifiers in fixtures.

## Chalk engagement comparison

Issue #4 requires comparing surface contact with a deliberate engagement gesture. The native XR chalk selector now offers two **provisional, session-local** modes; neither is declared the final hardware control scheme:

- Near surface: existing right-index contact/lift hysteresis.
- Surface + left-hand pinch: open the left thumb/index first, pinch while the right index contacts the slate to draw, then release the pinch or lift the right finger to complete. Pointer controls are unchanged.

The offhand classifier uses the existing Godot [XRHandTracker](https://docs.godotengine.org/en/4.6/classes/class_xrhandtracker.html) left index/thumb tips, requiring valid/tracked finite positions. Pinch engages at≤2.5cm and releases at≥4cm; the intervening band preserves the held state. These are engineering starting values, not measured ergonomic thresholds. Its positions use the existing metre-scale XR rig assumption; actual native transforms/hand-source quality remain unverified.

Offhand tracking loss, nonfinite data, nonincreasing timestamps, gaps>150ms, coordinate-frame changes or centroid jumps>15cm disarm the gate. Right/session input loss also resets it. Reacquiring while still pinched cannot start chalk; open then pinch again. Tracking failure cancels paid input and pauses active local training through the existing interruption path. Switching mode also cancels/preserves spending and pauses; recovery requires explicit Resume. No poses, session policy or wall clock are added to domain history.

Right-hand menu contact is independent of the offhand gate, so a missing left hand cannot trap the player in this mode. Menu capture cancels chalk and resets pinch arming; after menu use, open the left hand before drawing again. The selector/hint show the mode and whether to open, pinch or restore tracking. Pose replay disables selection and preserves its version 1 explicit engaged flags.

The strict smoke adds RITHMATICS_ENGAGEMENT_OK. It registers a synthetic Godot hand tracker and drives the normal fingertip/deposition path: both modes produce the identical final circle snapshot and chalk spending; release completes; loss cancels without refund; reacquisition does not auto-draw; mode changes preserve pause. Separate checks exercise hysteresis and stale/gap/frame/jump/nonfinite cases. A real world-space dropdown is used with the offhand missing to return to surface mode without chalk spending. This is software behavior, not a measured input-quality/comfort comparison or proof of optical tracking.

Hardware comparison still needs both modes on Quest3/Aura under representative lighting: completion/false-contact rates, static jitter and dropout/rearm counts, visible latency, precision near weak arcs, two-hand fatigue/reach and subjective comfort. Use observed results to select defaults and tune thresholds; do not choose from synthetic smoke scores.

Clean `aecbf03` [Quest](../fixtures/platforms/engagement-quest-arm64.json) and [Android XR](../fixtures/platforms/engagement-androidxr-arm64.json) packages pass signature,16 KiB alignment, exact extension and scoped manifest checks with the engagement experiment. Rebuilt twelve-marker smoke and all existing pose cadence/negative cases pass. Independent reviews approved, including the tracking-feedback latch. Packaging/synthetic input cannot establish native device behavior or select the more comfortable mode.
