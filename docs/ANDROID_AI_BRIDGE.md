# Android AI spool development bridge

Contributes to #11 and #15. This provides an explicit ADB development transport, normally over USB, between a debuggable Rithmatics app and the existing host worker. It does not provide an untethered production backend, run providers, or establish model quality/device behavior.

## Run with an authorized test device

Build an updated debug APK that includes transport version1, install it on your own test device, authorize ADB debugging and launch the game. Existing older APKs do not publish the metadata this bridge requires. For an update that keeps the same Android app identity, rebuild with the previous development keystore via `--debug-keystore`; do not erase app data to change signing keys. The [Android XR build](ANDROID_XR_EXPORT.md) describes packaging; no Android device is attached to this development session.

```sh
adb devices -l
python3 tools/bridge_android_ai.py \
  --serial YOUR_AUTHORIZED_DEVICE_SERIAL \
  --package org.rithmatics.androidxrlab \
  --host-root build/device-ai --watch
```

The bridge prints `host_spool`. In a separate host terminal, explicitly configure the provider as in [README](../README.md#saves-and-model-worker), then run the existing worker with that absolute directory:

```sh
cargo run --locked -p ai_worker -- --watch /absolute/printed/host_spool
```

Provider credentials remain in the worker terminal. The bridge never reads env files or invokes a provider. On the device, Ask Sera creates dialogue jobs; the model-rival toggle enables tactical jobs. The existing worker budget remains 24 calls per spool and two attempts per job; a new bridge does not reset it. No new hosted inference was authorized or performed by this implementation. Current dialogue semantic quality and local model latency remain unresolved.

The tool requires Python3.9+ on a POSIX development host, ADB and an explicit device serial. Package choices are limited to the four project debug app identities. It accesses only `files/demo-history-v2.ai` under that app's `run-as` sandbox. Godot4.7.2 maps Android user data to the app's files directory ([pinned JNI mapping](https://github.com/godotengine/godot/blob/4.7.2-stable/platform/android/java_godot_io_wrapper.cpp), [Java files directory](https://github.com/godotengine/godot/blob/4.7.2-stable/platform/android/java/lib/src/main/java/org/godotengine/godot/GodotIO.java)). No journal, room mesh, camera data or credentials are pulled. ADB authorization and debug `run-as` access are prerequisites, not bypassed by the tool.

Watch polls at 0.5-second intervals for at most one hour. ADB operations have ten-second timeouts; disconnect/read/validation failures stop the bridge. Reconnect and rerun against the same host root to retain requests, results and budgets. One OS-held bridge lock protects that root. Do not delete a live lock to force access. The bridge does not automatically start, restart or cancel the provider process; old work may finish after disconnection but remains subject to scope/staleness validation.

## Transport contract

The authority publishes bounded `transport.json` sidecar metadata: transport version, save stream ID, domain schema and ruleset. It is separate from storage format3 and domain protocol2. Existing request/result bodies and histories are unchanged. A spool already bound to a different identity is refused. Legacy unbound local spools receive metadata on first sync; this does not retroactively authenticate their old artifacts.

Host files live under `<host-root>/<stream-id>`. A complete observed request listing is gathered before host cancellation changes, with identity rechecked afterwards. Active jobs are bounded to16, requests to32 KiB and results to64 KiB. Request bytes are immutable; conflicting reuse stops the bridge. Cancellation leaves a host tombstone and original bytes; reappearing identical work can reconnect without resetting worker budgets. A stream change cancels outstanding work in the preceding host scope. Concurrent app changes can still race transport; the authority resolves them.

Deliveries are atomic sidecar renames named `<stream-id>.<job-id>.bridge.json`. An envelope carries the stream ID, SHA256 of the exact request, and either the original recorded ModelResult or Unavailable. Worker failure text is never copied. The envelope preserves result JSON bytes and is bounded to66,048 bytes. Naming and receiver validation both prevent a delayed old-save result from being mistaken for a fresh job with the same number. Misbound save/request/job identities are quarantined without retiring fresh work. A bound malformed/invalid answer retires its own job and is quarantined, allowing dialogue retry instead of leaving it pending indefinitely. A valid result still passes existing core job/version/context/phase/resource/staleness validation before becoming an accepted event. Scheduled results wait for their due turn and resumed clock through the same hold policy as direct local results.

Successful accepted outputs remain recorded in domain history. Re-delivery cannot spend chalk or apply effects twice. Transport files are not domain truth; a lost sidecar can be retransmitted from retained host artifacts. The bridge adds no client Internet/camera/location permission and sends no provider API key to the device.

## Software validation and remaining work

Tests use a fake app sandbox, a local ADB argument/stdin/shell shim and the real Rust authority. A recorded fixture transfers through the bridge, launches one actual saw-wave action, charges600 chalk once, and matches checkpoint/full audit/reopen. Other checks cover wrong stream/request/job identity, oversized deliveries, scheduled hold/resume, explicit unavailable outcomes, cancellation/reconnect, fresh streams, immutable conflicts and private failure-text exclusion. No live provider or real ADB device is used by these tests.

Actual device storage paths/run-as behavior, Android shell command compatibility, USB disconnect timing, transfer latency and live model-driven headset encounters still require device tests. This development bridge does not replace the milestone's hardware walkthrough, accurate dialogue, fast tactical model or untethered transport requirements.

The clean `cbb4c95` [Android XR bridge package](../fixtures/platforms/androidxr-ai-bridge-arm64.json) passes signature, manifest, native-library, notice and 16 KiB alignment checks. Its debug signer certificate matches the preceding Android XR package, preserving update signing identity. This confirms packaging only; installation and data-preserving update behavior remain untested on a device.

The Quest manifest experiment uses the additional scoped package `org.rithmatics.questlab`; select it explicitly with `--package`. Its storage path/ADB behavior remain subject to the same unrun device checks.
