# Local training interruption recovery

Contributes to #3, #4, #10 and #15. This policy applies to the single-player laboratory. It is not a multiplayer pause authority policy.

Application focus loss cancels unfinished contact, clears the desktop mouse latch, advances the adapter input-frame identity and pauses an active live duel through the existing authoritative `SetPaused` command. Already deposited chalk remains spent. The logical combat accumulator is cleared; focus return does not consume the hidden interval or resume automatically. Start/Resume requires application focus.

In XR, loss of the tracked right-index position, a nonfinite fingertip, a non-focused OpenXR session, or a reported tracking fault also interrupts and pauses. OpenXR visible/synchronized/stopping/loss/exiting/recenter signals invalidate current input immediately. The next frame checks session state and tracking again. Recenter does not relocate accepted chalk or claim to repair alignment; inspect placement before choosing Resume. Repeated unavailable samples do not append repeated pause commands. Concede remains available for recovery.

Start/Resume requires current XR input availability. Reacquisition leaves training paused until the player chooses Resume. The spatial controls remain sampled while paused. Tracking faults include excessive motion, insufficient features and not-tracking. An Unknown tracking status is tolerated when the runtime does not report head-tracking feedback; a tracked finite fingertip and focused session are still required. This fallback is not proof of valid head tracking or a complete capability audit.

Godot owns the runtime/session callbacks and device polling. Core rules, historical pause events and saved schema are unchanged. Pause is persisted to the live authority even when presentation is showing a historical breach. Failure to persist interruption cancellation or pause stops local play until reopen.

## Validation

After rebuilding the extension, run the strict smoke and pose suite:

```sh
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot
```

The smoke requires `RITHMATICS_TRACKING_PAUSE_OK` alongside the existing seven markers. It covers paid partial attack cancellation, no projectile activation/refund, no repeated pause receipt, blocked Resume with unavailable input, explicit recovery, actual OpenXR signal connections/emission without initializing a runtime, focus-out/in clock freezing, saved-pause reopen equality, concession, live-state interruption guards during historical review, and fail-closed rejected buffered deposition through focus loss and same-frame XR polling. Pose replay remains an isolated drawing harness and does not synthesize XR availability or pause events.

Godot documents [OpenXR session states and lifecycle signals](https://docs.godotengine.org/en/4.6/classes/class_openxrinterface.html) and [tracking-status values](https://docs.godotengine.org/en/4.6/classes/class_xrinterface.html). Synthetic signal emission verifies software wiring, not native delivery/order. Real head/hand faults, system menus, headset removal, suspend/resume, relocalization, frame pacing and device restart remain untested without hardware.
