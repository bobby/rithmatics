# Session-local virtual slate placement

Contributes to #3, #4, #10 and #15. This is manual placement of a virtual horizontal slate. It does not detect a physical table, create an anchor, or establish target-device tracking support.

When the first usable XR input sample arrives, the laboratory places the slate relative to the current view. **Place virtual slate in front of me** repeats that action. It uses the horizontal viewing direction and current view position, with the near circle marker 0.35 m ahead and the surface 0.75 m below that view. Looking almost vertically or receiving nonfinite reference values rejects placement. No tracking-origin floor height is assumed.

The spatial sidebar offers discrete Raise/Lower (2.5 cm), Nearer/Farther (5 cm) and Turn left/right (5°) actions. Height stays 0.2–1.25 m below the captured reference view, the near marker 0.1–0.85 m ahead of it, and heading within ±45°. These are provisional laboratory bounds, not ergonomic measurements. Turning pivots around the near circle marker to preserve its reach. Movement is relative to the captured reference, not continuous head following. Recenter captures a new reference and resets these adjustments. Entering XR discards any desktop-preview placement reference so the first usable XR sample captures a fresh XR view.

Before a changed placement is applied, the client cancels unfinished contact, retains normal deposition spending, invalidates the input frame, clears accumulated combat time and authoritatively pauses an active duel. If cancellation/pause cannot be persisted, the slate does not move and local play stops until reopen. Recover tracking and choose Resume deliberately. Ordinary placement during preparation does not rewrite logical chalk, refill supplies or reset damage. The menu moves with the virtual slate.

Placement controls appear with the world-space sidebar. They also work with isolated `--spatial-menu-preview`, using the desktop camera as a synthetic reference. Pose replay hides/disables placement; its normalized fixtures retain their original frame. Placement is session-local and is not stored as a durable world anchor. Restart and native recenter/relocalization still require checking alignment. No room mesh or physical location is sent to models.

## Validation

After rebuilding the extension:

```sh
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot
godot --path godot -- --spatial-menu-preview
```

Strict smoke requires `RITHMATICS_SLATE_PLACEMENT_OK` alongside the previous nine markers. A synthetic translated/rotated view checks near-marker placement, heading-pivot invariance, height/depth adjustments, identical authoritative preparation state, paid attack cancellation without activation/refund, pause, invalid/vertical reference rejection and logical/world round trips. These checks do not verify native joint/head conversion or physical surface alignment.

Headset reach, readability, hand/head tracking quality, origin conventions, actual first-sample startup, passthrough, suspend/relocalization behavior and comfortable bounds remain unverified. Automatic planes, durable/shared anchors and vendor integration remain open. This manual path is not evidence to close the Quest/Aura release gate.

Rebuilt ten-marker smoke, seven pose scenarios at fast/30/144 FPS and 16 fail-closed pose cases pass locally. Tests also cover all nudge bounds, no-op boundary idempotence, preview-to-XR reference reset, and actual spatial placement/height buttons while their own menu moves. A synthetic sidebar capture was inspected. Independent reviews approved after fixing the preview/XR transition. Hardware tests remain unrun.
