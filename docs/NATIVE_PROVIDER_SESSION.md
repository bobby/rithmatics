# Native scene and HTTP worker validation

Issue [#96](https://github.com/bobby/rithmatics/issues/96) validates the actual Godot laboratory scene, GDExtension, local authority and separate ordinary `ai_worker` process together. All HTTP responses are **synthetic loopback fixtures**. There is no hosted mode, inference, credential loading or semantic-quality claim.

## Run on this Mac

Close the laboratory before rebuilding. From the repository root:

```sh
python3 tools/build.py
cargo build -p ai_worker --locked
godot --headless --path godot --editor --import --quit
python3 tools/validate_native_session.py --output build/evaluations/native-session-1
```

Use a new output directory for each run. The helper refuses existing directories, never resumes a stopped run, and stops only its own client/worker processes. It launches two headless Godot processes sequentially and one worker across the planned restart. Inspect `report.json`, client/worker logs, `http/*.json`, stage snapshots and `audit.json`. Success requires `RITHMATICS_NATIVE_SESSION_OK`; failures retain partial artifacts with `passed=false` once execution starts.

The private `--provider-session=ABSOLUTE_CONFIG` flag is for this helper. It rejects other developer modes before opening a journal. Initial execution requires a fresh `<output>/history.json` and spool; phase2 requires the first phase's receipt/save. The ordinary save is never opened as the session authority; its manifest hash is compared before/after. Keep ordinary play closed while testing. The helper allowlists process essentials, explicitly supplies dummy credentials and loopback endpoints, and reads no `.env` files. It exercises experimental Snap/Savant formatting with synthetic replies carrying the expected model strings; these strings are not vendor provenance. Accepted results identify `loopback-fixture`.

## Verified path

1. Teaching generation goes over HTTP. An intentionally Unclear review causes one bounded revision; supported dialogue is displayed.
2. A synthetic circle starts the first duel. The **ordinary scene `_process` loop** polls results, advances time and schedules two tactical turns. Both worker attempts for the first request receive HTTP503, producing a scripted fallback. The next request produces an accepted round wave.
3. Player saw-wave fixtures finish the duel outside the measured tactical window. Reflection refers to the actual breach; Study earns diameter bracing; rematch dialogue retains that original Player learning source.
4. A new native process restores the exact full snapshot/source with unchanged manifest bytes before further commands.
5. Two paid diameters precede the next duel. Two ordinary scheduled turns accept saw-wave choices. Explicit pause permits stable reviewed Teaching dialogue.
6. The parent terminates and waits for its worker, then requests another line. The actual pending-dialogue button cancels it after one second. No further HTTP calls occur, pending work clears and the paused duel remains usable.

The read-only `session_audit` example fully re-decides history and exports typed batches/state. Verification requires one 600-chalk charge per rival action, matching accepted completion events, actual round/saw projectiles within due/grace bounds, four approved dialogue chains plus the initial Unclear/revision, correct breach/Study ownership and no pending work. Worker reservations must match physical HTTP attempts; accepted response hashes must match recorded synthetic responses. Bounded process waits reject script errors even if Godot exits zero.

```sh
python3 tools/test_native_session.py /opt/homebrew/bin/godot
```

This runs the whole session, then rejects six corrupted audits, five invalid mode combinations and attempted output-directory reuse. Linux CI runs the same integration with its pinned runtime.

## Limits and next gate

This is headless native scene integration, not a rendered human playthrough. It establishes no live-provider latency, prose quality, focus recovery, physical tracking or headset usability. Automated mode ignores desktop input/focus and draws synthetic whole strokes. Normal polling/ticking/scheduling continues; fixture finish advances are excluded from realtime claims. The outage step verifies cancellation, not the separate 120-second timeout policy.

The previous campaign assessment allowance is closed. A hosted session still needs a reviewable execution mode and fresh approval covering endpoints/models, request/attempt limits, a one-use allowance, failure-stop rules and prose review. This helper cannot enable hosted calls via environment overrides. Native defaults remain unchanged; the milestone stays incomplete until live-quality and Quest/Aura gates have evidence.

## Recorded clean-source run

Clean commit `9c473b1` passed on macOS ARM64 with Godot 4.7.2 and the existing debug extension/worker. The [retained receipt](../fixtures/ai/native-http-session-v1.json) records all 75 artifact hashes and the raw report hash; complete local evidence is in `build/evaluations/native-session-reviewed/`.

All 15 HTTP calls were synthetic: five generation calls, five reviews and five tactical attempts (two intentional 503 failures for the same request). The fallback/round attacks occurred at ticks 182/422 in duel 1 (the first fallback was due at 180 and acted two ticks later); the two accepted saw attacks occurred at 180/420 in duel 2. Each charged 600 chalk once. The two ordinary tactical windows ran about seven wall-clock seconds each; this measures local fixture integration, not a model or motion-to-photon latency. Exact restore, full re-decision, original-breach learning and stopped-worker cancellation passed. The repeatable integration and six corrupted-audit/five invalid-mode checks also passed independently in both reviews.

The separate [completed bounded hosted assessment](NATIVE_RIVAL_ASSESSMENT.md#actual-result-and-decision) reuses this scene/worker path through a recording relay. The helper on this page remains loopback-only; the completed hosted allowance is closed.
