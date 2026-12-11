# Local circle arc inspection

Contributes to #5, #6, #10 and #15. The laboratory exposes local integrity values already supplied by the accepted state; it adds no combat formula or defense HP pool.

Enable **Inspect circle arcs (no chalk)**, then hover the pointer over a circle edge or bring a tracked fingertip within the existing 3.5 cm slate lift band. The sidebar shows owner, arc index, geometric quality, deposited material, construction support, total capacity, accumulated damage and remaining local resistance. A cyan cross marks the selected fitted arc midpoint. Zero remaining resistance is labeled BREACHED. The cross is an inspection marker, not repaired chalk.

Picking finds the nearest original boundary segment within 5 cm and uses the same angular segment attribution as rendering. The tolerance is a provisional UI choice, not damage, collision or recognition policy. Both player and rival geometry are inspectable in this single-player laboratory. Competitive information visibility remains a later policy.

Entering inspection cancels unfinished magic before switching modes. Previously drawn buffered/deposited marks retain their normal spending; no construction is activated or refunded. Pointer/fingertip selection itself spends nothing and issues no combat commands. Switch inspection off to draw. Combat continues unless explicitly paused. The spatial menu remains usable, including tool selection, pause and recovery. Pose replay disables the inspection toggle to preserve the fixture input path.

Before/after breach review uses the displayed historical values and labels them REPLAY. Moving between those views updates the same selected arc, showing the transition to zero resistance. Return restores live values; inspection cannot change the saved encounter. Rematch/erasure removes stale selections when their defense disappears.

Capacity and resistance are read from the Rust adapter's render projection, not recomputed in GDScript. The scene only picks a rendered arc and presents its numbers. No model inference, private room data, network service or save schema changes are involved.

![Synthetic desktop arc inspection readout and selected arc marker](images/arc-inspection.png)

The isolated `--capture=...` fixture selects an accepted circle edge. Replay captures retain their replay state, including paid marks without an active defense. No room/player data appears in this capture.

## Validation

Rebuild the extension, then run:

```sh
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_pose_replay.py /opt/homebrew/bin/godot
```

The strict helper requires `RITHMATICS_ARC_INSPECTION_OK` in addition to the previous eight markers. Synthetic checks cover before/after decisive-hit inspection without live mutations, cancellation with retained paid chalk, read-only pointer/fingertip input, live local damage and material repair with unchanged accumulated damage. The picker/render tests use software slate coordinates; physical pointing accuracy, readability and comfort remain unverified without a headset.

Rebuilt nine-marker smoke and seven pose scenarios at fast/30/144 FPS pass; 16 negative pose cases fail closed. The desktop render was inspected and help wrapping corrected. A graphical dropout replay capture preserves a null player defense and prints both replay/capture success markers. Independent reviews approved the behavior and identified the subsequently fixed capture guard. Hardware usability remains unrun.
