# Local aggregate session diagnostics

Issue [#87](https://github.com/bobby/rithmatics/issues/87) prepares the measurement path for #3/#4/#15. Collection is **off by default**. A capture records application process intervals and input counters locally; it is neither a hardware acceptance result nor a motion-to-photon latency measurement.

## Run on the Mac

Requires a development build containing this change; the earlier `d1b21a6` Mac ZIP does not contain these diagnostics. Close other game instances before rebuilding.

```sh
python3 tools/build.py
mkdir -p build/diagnostics
godot --path godot -- --diagnostics="$PWD/build/diagnostics/mac-session-001" --diagnostics-seconds=300
```

Play normally. Close the game normally or keep it running until the capture limit. Read `build/diagnostics/mac-session-001/report.json`. Select a new directory name for each session; existing directories/files are refused. The parent directory must already exist. Capture completion does not quit or pause gameplay. Launching diagnostics does not launch a model worker.

`--diagnostics-seconds` is optional (default 300, range 5–600 integer seconds) and requires `--diagnostics`. A fresh `user://session-001` directory is also supported under Godot's application user-data directory. Android argument delivery/report retrieval still require actual device verification; use the separate target packaging instructions rather than assuming a desktop command installs/launches on a headset.

## What the report means

| Field | Scope |
| --- | --- |
| `frame_ms` | Monotonic time between consecutive application `_process` callbacks. Startup-to-first-callback delay is excluded. Exact min/max/mean; nearest-rank p50/p95/p99 use 1 ms upper-bound buckets. Intervals>1000ms use an explicit overflow bucket with no finite percentile upper bound. This is not display presentation, GPU time, sensor age or end-to-end input latency. |
| `input_samples`, `input_available_samples` | Samples reaching the XR hand-consumption path; availability combines right hand, experimental offhand gate and session/focus prerequisites. Pointer/pose replay does not populate these counters. |
| `input_unavailable_transitions`, `input_recoveries` | Available→unavailable and unavailable→available transitions after the first sample; repeated unavailable samples do not count as new transitions. They are not counts of optical tracker failures. |
| `input_frame_changes`, `input_nonincreasing_times`, `input_gaps_over_150ms` | Adjacent adapter-sample frame/time discontinuities. Timestamps are application sampling times, not runtime sensor timestamps; gaps can include suspension or application stalls. |
| `contact_points/begins/lifts/cancellations` | Interpreted fingertip updates observed by the scene. These are not successful geometry activations, authoritative command receipts or inventory accounting. A cancelled contact also counts as a lift. |
| `interruption_requests` | Calls to the existing local interruption policy, including focus/tracking/session failures and deliberate input-mode/placement changes. These are not necessarily distinct physical failures. |
| `context`, `xr_active_seen` | Godot version, OS family, ARM64/headless flags, launch-mode classification and whether an observed process frame had the XR adapter enabled. Synthetic smoke may exercise XR paths without hardware; no field attests to a real device/runtime. |

Duration is checked on process callbacks; a stall/suspension can delay report creation and make elapsed time exceed the requested limit. A one-million-frame hard limit additionally bounds collection. Memory uses a fixed 1002-bin histogram and scalar counters, without per-frame records. Collection stops on the limit or tree exit. A successful report marker only means the report was written, not that gameplay/hardware passed. Graceful errors may also produce a tree-exit report. Forced termination, crashes or power loss can lose/truncate the report; this is not a durable domain journal.

No pose coordinates, head/hand transforms, camera images, room meshes, anchors, location, player/save identifiers, dialogue, credentials, output paths or wall-clock dates are included. Nothing uploads automatically. Collection does not modify commands, tracking recovery, model defaults or save interpretation. Delete the local capture directory when no longer needed; retention is manual. Counters and histogram updates still add some CPU work, so use paired diagnostics-on/off device runs when assessing performance overhead.

For hardware acceptance, separately record exact device/OS/runtime/plugin/build versions, renderer, engagement mode, lighting and test activity. Static jitter, drawing accuracy, physical drift, false engagement, comfort, thermal behavior and visible latency still need dedicated physical observations; do not infer them from these aggregate counters.

## Validate without hardware

```sh
python3 tools/test_session_diagnostics.py /opt/homebrew/bin/godot
python3 tools/smoke.py /opt/homebrew/bin/godot
```

The diagnostics runner checks deterministic clock/histogram values (including overflow/regression), transition semantics, duration/frame limits, disabled behavior, malformed arguments, no-overwrite behavior and unchanged complete native pose-replay output with diagnostics enabled. A separate isolated smoke capture must observe synthetic XR input/recovery, contact cancellation and interruption counters. Saves and synthetic AI results remain under a temporary directory; no worker or provider is run. Ordinary smoke remains a separate regression gate, including fresh-process restore. These checks establish collection wiring only.
