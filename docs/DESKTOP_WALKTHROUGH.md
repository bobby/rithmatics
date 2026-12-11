# Synthetic desktop walkthrough

This is a reproducible presentation of the current chalk laboratory for milestone issue #15. It uses synthetic fingertip strokes and the scripted rival in an isolated in-memory authority. It does not demonstrate headset input, a live model, persistence across process restart, multiplayer or real input latency. The full milestone remains incomplete.

## Run and record

Use the pinned Rust/Godot setup in [README](../README.md). Close any running laboratory before rebuilding its extension.

```sh
python3 tools/build.py
python3 tools/test_walkthrough.py /opt/homebrew/bin/godot
godot --path godot --xr-mode off --fixed-fps 30 -- --walkthrough
python3 tools/record_walkthrough.py --output /tmp/rithmatics-walkthrough-new
```

Replace the Godot executable path for your installation. The recording helper pins Godot 4.7.2, rebuilds the extension and requires a fresh output directory. Output inside the repository must be under ignored `build/`. No encoder or model downloads occur. Player journal loading, adapter XR setup, model polling and ordinary input are disabled in this mode, including malformed `--walkthrough` prefixes. The recording helper also forces engine startup XR off; use `--xr-mode off` when invoking it manually because exported XR presets can initialize OpenXR before the script runs. Other developer modes cannot be combined with it.

Recording creates `walkthrough.avi`, sixteen checkpoint PNGs in `frames/`, `capture.log`, `build.log` and `report.json`. Godot MovieMaker supplies the AVI; the report checks its dimensions, frame rate and frame count against the completed driver. If the installed system `avconvert` can read it, an MP4 is also produced. On the measured macOS host it could not read Godot's AVI, so **no MP4 is claimed**. Use a player that supports MJPEG AVI or inspect the PNG checkpoints; keep the large movie outside Git. Encoder failure is recorded separately from walkthrough failure.

The underlying opt-in `--walkthrough-output=EXISTING_EMPTY_DIRECTORY` captures viewport images only and requires a rendering display. Headless mode can validate the sequence without image output. The presentation is authored for 1440×900 at 30 FPS: 1310 driver frames, approximately 43.7 seconds. MovieMaker may include one additional initial render frame. These are offline presentation times, not device performance measurements.

## What it demonstrates

The sixteen stages prepare a 5 m ordinary-chalk loadout, draw a deliberately imperfect circle through the actual fingertip/deposition path, inspect its weak arc, exhaust chalk on a paid invalid mark, refill, begin a scripted duel, inspect an actual hit, retrace that arc, compare retained damage and added material, trade drawn saw attacks until a breach, inspect the accepted before/after impact, study the breach, rematch with remembered progress and draw the newly unlocked diameter.

No outcome or unlock is injected. Existing core rules accept or reject commands and drive the encounter. The driver pauses to inspect damage and advances combat at two logical ticks per presentation frame during its combat stages. Synthetic stroke samples use authored timestamps and bounded chunks. This illustrates the existing demo adaptations, not canonical formulas or human drawing skill.

![Synthetic desktop rematch with learned diameter bracing](images/walkthrough-rematch.png)

## Evidence and limits

The retained [capture report](../fixtures/presentation/desktop-walkthrough-v1.json) pins source commit/dirty status, Godot version, movie and checkpoint hashes, arc projections and accepted progress. It is not a saved authoritative journal. `tools/test_walkthrough.py` checks the actual headless sequence, six deliberately corrupted reports, ten malformed/conflicting developer invocations and two optional-encoder failures. CI runs this after the native extension build.

The recording helper rejects failed process exits, script errors, missing/duplicate completion markers, incomplete checkpoints, unexpected AI jobs, missing local damage/repair evidence and missing progression. Existing [pose replay](HARDWARE_FREE_VALIDATION.md), [state history](LOCAL_STORAGE.md) and [model evaluations](REVIEWED_DIALOGUE.md) establish their own narrower properties. This walkthrough supplies no new model-quality or restart evidence. Actual Quest/Aura playthroughs and live AI quality remain required.

The clean `d255f97` capture completed all sixteen stages and produced 1311 AVI frames at 1440×900 (141,285,182 bytes). The scripted duel won at tick 646 by breaching rival arc 36; the rematch retained one accepted encounter and learned bracing. Its checkpoints match the development run. Rebuilt twelve-marker native smoke, seven pose scenarios at fast/30/144 FPS with sixteen negative cases, and all walkthrough/encoder checks pass. Independent simplification/code reviews approved after the optional-conversion failure fix and XR wording clarification. Hardware tests remain unrun; no new provider calls occurred.
