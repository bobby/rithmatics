# Rithmatics

A first-person chalk-combat RPG inspired by Brandon Sanderson's *The Rithmatist*: draw geometric defenses with a tracked finger, command chalklings, and face persistent AI rivals and wild chalklings.

**Status: implementation in progress.** A native Godot chalk laboratory and headless Rust combat/state tests are available. The [local adaptation and scripted loop](docs/LOCAL_DEMO_ACCEPTANCE.md) cover the minimal integrity/chalk/offense features. The milestone is incomplete: live-model quality and Quest/Aura validation still need evidence; broader canonical constructions remain unresolved. See [implementation status](docs/IMPLEMENTATION_STATUS.md). The obsolete prototype has been removed; it remains available in Git history.

## Start here

- [DESIGN.md](DESIGN.md) is the authoritative game and technical design. It distinguishes decisions, proposals, and unresolved questions.
- [AGENTS.md](AGENTS.md) gives instructions for agent development sessions.
- [Demo rules](docs/DEMO_RULES.md) separates checked source concepts from implemented adaptations and remaining canon questions.

## Core ideas

- Circle integrity comes from geometric analysis and damage to specific parts of the defense.
- Chalk supply is the magic resource. Buy or craft supplies before venturing beyond safe areas; formulations may carry tactical tradeoffs.
- Player HP is separate from chalk and circle integrity.
- Freehand drawing is a skill; tracking noise and tracking loss must be handled explicitly.
- Real models drive dialogue, memories, decisions, planning, art, and evaluated new combinations of the rules.
- Begin with one persistent AI rival, then add co-located PvP and cooperative wild-chalkling encounters.

## Technical direction

Godot 4 with [godot-rust](https://godot-rust.github.io/) (`gdext`), organized into three layers:

| Layer | Owns |
| --- | --- |
| Engine adapter | XR/platform input normalization, Godot lifecycle, scene updates, presentation |
| Pure Rust game core | Geometry, `glam` math, `rapier3d` physics, rules, state transitions, AI/plugin contracts |
| State and multiplayer | Local/remote authority, persistence, events, synchronization, external workers |

The core has zero engine or backend SDK dependencies. SpacetimeDB remains a candidate remote backend; the [local feasibility evaluation](docs/SPACETIMEDB_FEASIBILITY.md) defers adoption for the first demo. Domain events support replay and persistent relationships; CRDTs support collaborative planning/editing where appropriate. WASM plugins are planned for user and model-generated extensibility; runtime selection remains open.

Targets, in order:

1. Android XR/XREAL Aura and Quest/Quest 3.
2. Steam Frame and tethered display glasses, with capabilities checked per device.
3. Apple Vision Pro through the Godot visionOS path.

Platform APIs differ. OpenXR support alone does not guarantee hand joints, planes, anchors, scene meshes, or a working gdext export. See the device matrix in DESIGN.md.

## Development

Use Rust **1.99.0** (pinned in `rust-toolchain.toml`), Python 3, and Godot **4.7.2** (the Homebrew installation). gdext is pinned to **0.5.6**, targeting API **4.6**. Native smoke tests pass with both Godot 4.7.2 and 4.6.3 on macOS ARM64; Android debug packages pass local inspection; device launch and visionOS exports are not verified. Do not use the old Makefile.

```sh
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 tools/build.py
godot --headless --path godot --editor --import --quit
godot --path godot
```

Replace `godot` with your executable path if needed. `tools/build.py` copies the extension into the library path declared in `godot/rithmatics.gdextension`. Stop Godot before rebuilding its loaded library. The helper also pre-registers the extension before the first editor import, following the [gdext bootstrap guidance](https://godot-rust.github.io/book/intro/hello-world.html#extension_listcfg), preserving other registrations. This avoids a reproduced Godot 4.7.2 first-discovery shutdown crash; import/smoke still rejects all native/script errors.

```sh
# Isolated smoke test; no credentials or saved-game changes:
godot --headless --path godot -- --smoke
# Visual fixture; requires a display/GPU:
godot --path godot -- --capture=/tmp/rithmatics-demo.png
```

For a strict import-and-smoke check, run `python3 tools/smoke.py /opt/homebrew/bin/godot` (adjust the executable path on other systems).

The smoke test must print `RITHMATICS_SMOKE_OK` and `RITHMATICS_LOADOUT_OK` / `RITHMATICS_SIMPLE_BOUNDARY_OK` / `RITHMATICS_SPATIAL_MENU_OK` / `RITHMATICS_TRACKING_PAUSE_OK` / `RITHMATICS_ARC_INSPECTION_OK` / `RITHMATICS_SLATE_PLACEMENT_OK` / `RITHMATICS_DIALOGUE_RECOVERY_OK` / `RITHMATICS_ENGAGEMENT_OK` (the strict helper also requires the progression and dialogue markers). Godot can return zero despite script errors, so inspect output as well as exit status.

Hold left mouse to draw around the near marker. Keys **1–7** select Circle, Brace, Repair, Round wave, Saw wave, Chalkling, and Erase. Draw a roughly 0.32 m circle, then click **Begin duel** or press Space. Draw attacks from your circle toward Sera's far circle; trace damaged arcs in Repair mode. A localized breach ends the duel; rematch/refill to practice again. Draw smooth alternating curves with the Round wave tool, or angular alternating crests with the Saw wave tool; straight lines do not activate attacks. Draw a small closed scout outline with tool 6: near a brace endpoint it binds as a guard, elsewhere it advances toward Sera. Press **A** to release/order scouts to attack or **H** to hold position. Guards intercept waves and fight enemy scouts; attacking scouts repeatedly bite one circle arc. Use **Review: before hit / After breach** after a duel to inspect its decisive damage. **Concede** permits recovery even while paused. Diameter bracing, scout binding/strength and wave-profile thresholds are explicit demo adaptations; exact canonical interactions remain under review.

Enable **Inspect circle arcs (no chalk)** to read local quality, material, support, capacity, damage and remaining resistance by hovering a circle edge. It also works in before/after breach review. Switch off to draw; combat continues unless paused. See [arc inspection](docs/ARC_INSPECTION.md).

In empty preparation, the [circle-rules selector](docs/SOURCE_BINDINGS.md) also offers source-backed two-/four-/six-point bindings. Draw scouts, then use **8 · Binding tether** from a circle point to a scout's current outline. First tether sets rotation; blue point guides are not chalk or reinforcement. Off-point tether junctions halve local capacity while retaining damage. The default diameter-brace training adaptation stays separate.

The default opponent is a labeled scripted baseline. Completed duels/bracing persist across rematches. Real models require the separate worker below.

Before drawing, choose ordinary chalk with a 20 m, 10 m or 5 m training supply. Refills and rematches restore your choice; geometry and per-meter cost stay the same. Selection locks after drawing, including cancelled or unrecognized marks; Rematch clears preparation. Existing saves keep 20 m unless you choose a loadout. See [training supplies](docs/TRAINING_LOADOUT.md).

New saves start as [apprentices](docs/PROGRESSION.md): diameter bracing is locked until you finish a breach duel and press **Study duel N's breach**. A loss can teach the technique; conceding does not qualify. The unlock persists across rematches/restarts and bracing still costs chalk. Existing saves retain their tools; **Start apprenticeship** explicitly opts into this progression during empty preparation. Other drawing tools remain available from the start.

New native-client duels pin [CounterplayV1](docs/RIVAL_COUNTERPLAY.md): a quick round probe does 3 local damage after 30 ticks, while brace pressure uses a heavier saw wave doing 4 after 42 ticks. Both cost Sera 600 chalk and can be intercepted by scouts. The help panel discloses the profile before combat. Resuming a legacy duel retains its original behavior; its model jobs remain versioned separately.

New circle input uses [simple-boundary validation](docs/SIMPLE_BOUNDARY.md): crossing, touching or retracing a boundary leaves a paid mark without activating a defense. Flawed simple circles keep their local quality; historical Circle strokes retain their old interpretation.

Drawing now deposits paid chunks during contact (up to 64 points, normally flushed every 50 ms), with a maximum of 4,096 points per stroke. Completion activates valid geometry; **Esc**, focus loss and tracking discontinuities cancel unfinished magic while retaining spent chalk and the last deposited mark. Ordinary fingertip lift completes a stroke. Exhaustion/point limits require a new contact; technical rejection does not charge rejected points. Local preview remains provisional until the chunk is accepted. Local training now pauses on application focus loss or unavailable XR input; recover input and choose Resume explicitly. See [tracking recovery](docs/TRACKING_RECOVERY.md). These timings have not been measured on a headset.

## Saves and model worker

An opt-in [compact spatial tactic format](docs/COMPACT_SPATIAL_TACTICS.md) retains every v11 visible geometry value while reducing the four measured request bodies by roughly 36–45%. The first local v12 request timed out and no result was accepted; native tactics remain v5. Smaller inputs alone do not establish faster or better model decisions.

The [short-output local review diagnostic](docs/LOCAL_BOOLEAN_REVIEW.md) uses the existing Bonsai model and four boolean judgments. Its clean nine-request run still falsely approved three unsupported replies; it is research only and does not change native dialogue or review defaults.

New **Ask Sera** requests use [reviewed dialogue](docs/REVIEWED_DIALOGUE.md): generation and semantic review are separate durable model jobs, and only an approved lesson is displayed. One rejected draft can be revised and reviewed again. `RITHMATICS_REVIEW_MODEL` optionally selects another chat model at the same endpoint; the default is the generation model. Model review is fallible; the current local reviewers fail the recorded semantic corpus, so this path remains experimental. Use `--review-corpus` or `--reviewed-dialogue` with the local evaluation helper for the new benchmark paths.

**Ask Sera** now uses [guided dialogue](docs/GUIDED_DIALOGUE.md): the model writes fresh prose grounded in an accepted observation and an applicable training-rule ID. The referenced rule appears under the response. New teaching contexts exclude locked bracing and unavailable study actions; generated prose still needs semantic evaluation. Historical jobs and tactical prompts retain their versions. Use `python3 tools/evaluate_local_rival.py --dialogue-only --output /tmp/rithmatics-guided-dialogue` for the separate nine-context local-model evaluation.

History lives at `user://demo-history-v2.json` in Godot's application user-data directory. The scene refuses gameplay if the save cannot open, preserving existing data. Only one writer can hold its lock. The OS releases journal and worker locks automatically when their processes exit or crash. Lock files may remain; do not delete a live lock file to force access. Keep the history and sibling `demo-history-v2.ai/` together; never copy results into an unrelated save. The v2 ruleset introduces real scouts and waveform validation. Streamed commands are an additive v2 protocol extension: older v2 journals still replay, while older executables cannot read histories containing the new command variants. Restart cancels any recovered unfinished contact without refunding accepted chalk. Prior v1 journals remain at their original filename; they are not silently reinterpreted, overwritten or migrated. The local store now checkpoints every 128 accepted command batches and keeps the recent tail in a checksum-protected storage-format-3 manifest. Full immutable history and a verbatim v2 upgrade backup live in the sibling `demo-history-v2.json.history/` directory. Keep that directory with the save. Existing v2 history is validated on open and upgraded only on an accepted write or explicit checkpoint; older executables cannot read the new container. Prior v1 magic rules are still not migrated. The combined referenced history plus manifest is limited to 64 MiB; nothing is automatically deleted. See [local storage](docs/LOCAL_STORAGE.md) for recovery, audit, platform and retention details.

After closing the game, audit a save by re-deciding its full history without model calls:

```sh
cargo run --locked -p state_local --example journal_audit -- '/absolute/path/to/demo-history-v2.json'
# Add --checkpoint to commit a checkpoint, reopen it and verify restoration.
```

For Android debug builds, an [ADB development bridge](docs/ANDROID_AI_BRIDGE.md) transfers scoped jobs/results to the host while keeping provider credentials off the device. It requires authorized debugging and does not run a provider or supply untethered transport.

The Rust `ai_worker` is a separate local process. It can use a chat-completions endpoint for dialogue and typed tactics, or TypeSafe's System One endpoint for tactics. Configure either provider independently. Credentials are never read by the Godot extension. Set these environment variables **only in the worker terminal**:

- `RITHMATICS_LLM_URL`: full chat-completions URL.
- `RITHMATICS_LLM_MODEL` and `RITHMATICS_LLM_API_KEY`: chosen model and credential.
- `RITHMATICS_LLM_PROVIDER_ID`: required logical provider label, such as `ollama-local`; use 1–64 ASCII letters/digits, dots, underscores or hyphens.
- `TYPESAFE_MODEL`, `TYPESAFE_API_KEY` and `TYPESAFE_PROVIDER_ID` (for example `typesafe`): required when configuring that endpoint for tactics or review.
- `RITHMATICS_TACTIC_PROVIDER`: `typesafe` (default) or `chat` (use the configured LLM with a strict legal-action JSON schema).
- Optional `TYPESAFE_ENDPOINT`: full URL, default `https://api.typesafe.ai/v1/systemone`.

See the [inference-job contract and evidence audit](docs/AI_JOB_CONTRACT.md). New worker configurations require these provider IDs; missing or invalid labels fail before HTTP. Labels identify the configured service, not a cryptographic vendor attestation. New HTTP results record the label beside model/prompt/hash/token metadata; endpoint URLs and API keys stay out of that record. Legacy results keep an absent provider ID rather than guessing one.

HTTPS is required except for loopback testing. The current v3 LLM endpoint must accept `messages`, `max_tokens` and JSON-schema `response_format`, and return `choices[0].message.content`, a model ID and token usage. Other provider compatibility must be verified separately. V3 dialogue selects an exact observed fact and generates a bounded lesson; factual slot membership and action legality are validated. Lessons still require quality evaluation.

```sh
# Use the sibling .ai directory of your Godot save:
cargo run --locked -p ai_worker -- --watch '/absolute/path/to/demo-history-v2.ai'
```

Click **Ask Sera** for dialogue and enable the model-sidecar checkbox for tactics. The worker reserves at most 24 calls per spool and two attempts per job, with an eight-second HTTP timeout and one-hour watch limit. Tactical jobs are requested up to three simulated seconds before an attack is due, held until that turn, and validated again on application. Inference never advances attack timing. A missing result falls back at the first scheduler poll at least two simulated seconds after the due tick; an explicitly failed job uses the baseline when the turn is due. One failed attempt cannot repeatedly requeue the same turn. Disabling model tactics or reopening with the default disabled setting cancels pending tactical requests. Wrong-kind, duplicate and stale results cannot act or spend chalk; accepted outputs are replayed without provider calls.

Provider use may incur charges. Tests and launching Godot alone make no live calls. Normal tests use synthetic contracts. Opt-in local model evaluation uses real inference; see [local rival evaluation](docs/LOCAL_RIVAL_EVALUATION.md) for procedure, evidence and quality limitations. Token usage is recorded, but a dollar-based spending cap is not implemented. The file sidecar is single-user development transport, not the production multiplayer boundary. It contains visible combat observations/results, not credentials or camera footage. References: [System One API](https://docs.typesafe.ai/api/system-one), [Choice](https://docs.typesafe.ai/primitives/choice).

For an already downloaded local Ollama model, set the worker terminal variables to the loopback endpoint (the key value is ignored by Ollama):

```sh
export RITHMATICS_LLM_URL=http://127.0.0.1:11434/v1/chat/completions
export RITHMATICS_LLM_MODEL=command-r7b:latest
export RITHMATICS_LLM_PROVIDER_ID=ollama-local
export RITHMATICS_LLM_API_KEY=ignored-local
export RITHMATICS_TACTIC_PROVIDER=chat
cargo run --locked -p ai_worker -- --watch '/absolute/path/to/demo-history-v2.ai'
```

No TypeSafe credentials are needed for this mode. The optional evaluation command `python3 tools/evaluate_local_rival.py --output /tmp/rithmatics-local-eval` uses a fresh synthetic encounter journal, four real local model jobs plus one warmup, then validates acceptance and restart/replay. It refuses cloud tags and downloads. It is separate from tests and CI. Use a fresh output directory for each run; model tags/digests and exact requests are recorded.

Add `--realtime` to the local evaluation command to advance combat with wall time while the worker infers, then stop that worker and verify one bounded fallback. This mode currently requires a POSIX host and isolates/kills its worker process group on timeout. It uses the same core/authority scheduler as Godot; it remains a headless benchmark rather than a headset playtest.

Add `--counterplay` to evaluate the new profile with sera-v5. Its report records actual projectile/scout effects and fails if the plain/braced cases do not produce different effects. Omit it to retain the legacy evaluation path.

## XR development

For repeatable development without a headset, use [hardware-free validation and pose replay](docs/HARDWARE_FREE_VALIDATION.md). After rebuilding the extension, run `python3 tools/test_pose_replay.py /opt/homebrew/bin/godot`, or view the synthetic trace with `godot --path godot -- --pose-replay="$PWD/fixtures/poses/circle.json"`. Replay uses isolated training state and the real fingertip/deposition path. Meta XR Simulator is the first candidate for runtime simulation; project integration remains unverified. Google's Android XR Emulator does not support Godot/OpenXR apps.

The scene includes an unverified OpenXR fingertip path and manually placed virtual table. A fingertip-operated spatial sidebar and isolated desktop preview now exist; see [spatial controls](docs/SPATIAL_CONTROLS.md). Session-local [manual virtual-slate placement](docs/SLATE_PLACEMENT.md) provides view-relative placement and height/distance/yaw nudges. Automatic plane/anchor providers, physical UI usability, runtime recenter/suspend behavior, vendor integration and device validation are pending. Checked-in ordinary/generic OpenXR and [Android XR Gradle](docs/ANDROID_XR_EXPORT.md) presets and a strict local APK exporter now exist; see [Android packaging and target blockers](docs/ANDROID_EXPORT.md). Display-only glasses are not assumed to supply positional or hand tracking.

For the Android native library, install `cargo-ndk`, the Android NDK and Rust `aarch64-linux-android` target, set `ANDROID_NDK_HOME`, then run:

```sh
python3 tools/build.py --android
```

This helper builds/copies an ARM64 library with 16 KiB ELF segment alignment. To produce and inspect a debug APK, use [the export helper](docs/ANDROID_EXPORT.md). Package checks do **not** prove Quest/Aura runtime support.

Develop headless geometry and state transitions independently of headset availability. Use recorded pose traces and canonical stroke fixtures. Keep Godot and backend concerns in their adapters. Validate localized breaches, chalk accounting, replay, and failure behavior before expanding content.

When contributing, update DESIGN.md for consequential design changes and keep this guide aligned. Report what was implemented, what was verified, and what still needs hardware or external services. Do not commit credentials, room scans, private player data, or generated build artifacts.

## Project and source material

Use the [downloaded original JPGs](docs/DIAGRAM_REFERENCES.md) as the authoritative diagram reference, starting with [two-/four-point circles](docs/the-rithmatist-interior-art_files/298px-Rithmatist_-_Circles.jpg) and [advanced bind points](docs/the-rithmatist-interior-art_files/298px-Rithmatist_-_Advanced_Bind_Points.jpg). Open the JPGs directly; the saved HTML and remote gallery are unnecessary. The [source ledger](docs/DEMO_RULES.md) separates inspected concepts from implemented adaptations.

This repository does not claim an official affiliation or permission to distribute the book's protected material. Canon verification, original game adaptations, generated extensions, and release planning are tracked separately in DESIGN.md. A repository/software license has not been selected for the new implementation.

Local reviewer evaluation also accepts an already installed MLX model directory or GGUF file through a loopback OpenAI-compatible server; see [commands and measured quality failures](docs/REVIEWED_DIALOGUE.md). The current rival dialogue remains experimental.

An opt-in [atomic semantic review experiment](docs/ATOMIC_REVIEW.md) prepares a Jev benchmark without API calls. Native defaults remain unchanged; live paid evaluation requires owner approval.

A separate [native/WASM replay probe](docs/WASM_REPLAY.md) executes four combat traces through the shared Rust core in native and installed Node WebAssembly runtimes. It does not establish SpacetimeDB compatibility.

An opt-in explicit speaker/addressee dialogue experiment and authored paired diagnostics are documented in [reviewed dialogue](docs/REVIEWED_DIALOGUE.md#explicit-speech-perspective-experiment). Native defaults remain unchanged; semantic quality is still incomplete.

A separate [Jev tactical-choice benchmark](docs/JEV_TACTICAL_EVALUATION.md) prepares four accepted synthetic states and a parallel request without credentials or calls. It exposes a scout-position observation gap; no new hosted tactical quality or latency is claimed.

Opt-in [spatial tactical context](docs/SPATIAL_TACTICS.md) adds visible slate geometry, scout positions and legal action paths through sera-v11. Offline `prepare-spatial` fixtures distinguish the previously aliased scout placements. Native scheduling stays v5; no new hosted inference or tactical-quality improvement is claimed.

The [local spatial-tactics experiment](docs/LOCAL_SPATIAL_TACTICS.md) retained two bounded Bonsai attempts: three v5 choices accepted/replayed, no validated v11 response, and timeout/queue-monitor failures. This does not justify promotion to realtime tactics or a positional-quality claim.

Pending Ask Sera requests can be cancelled with the same button. Native dialogue chains expire after a provisional 120-second session wait; review/revision does not restart it. Reopening a save grants recovered work a fresh wait. Existing call caps still apply to retries. See [outage recovery](docs/REVIEWED_DIALOGUE.md#client-outage-recovery).

A [Quest3/3S debug export experiment](docs/QUEST_EXPORT.md) adds required-hand declarations and an immersive launcher using Godot's existing OpenXR path, without staging the Meta SDK/addon. Packaging and hardware evidence are reported separately; no Quest runtime support is assumed.

The XR chalk selector offers provisional surface contact and an opt-in surface-plus-left-pinch experiment. Both use the same freehand geometry and spending rules. See [engagement comparison](docs/HARDWARE_FREE_VALIDATION.md#chalk-engagement-comparison); device comfort/latency comparison remains unrun.

A reproducible [synthetic desktop walkthrough](docs/DESKTOP_WALKTHROUGH.md) records drawing, local damage/repair, breach study and a learned rematch with the scripted rival. It is isolated from player saves and model workers; headset/live-AI/restart validation remains separate.

A bounded [combat prediction benchmark](docs/WORLD_MODEL_EVALUATION.md) replays recorded model decisions, compares legal action branches and tests local transition proxies without changing live combat. Run `python3 tools/evaluate_world_model.py --output /tmp/rithmatics-world-model` for the offline path.

The [construction source audit](docs/DEMO_RULES.md#construction-illustration-audit) verifies Basic Easton's open internal polygon and distinguishes instructional guides from combat lines. Exact bind-point placement remains unresolved; current diameter support/binding is an adaptation.

The [authorized Jev perspective diagnostic](docs/ATOMIC_REVIEW.md#authorized-explicit-perspective-jev-measurement) completed25 requests /100 judgments without retries or unavailable results. The strict policy accepted0/12 supported examples; the predeclared report-only shadow policy accepted3/12. Both withheld all13 unsupported examples but failed coverage, so neither is promoted. The completed single-use allowance remains preserved; the tactical probe is a separate unapproved experiment.

The owner-authorized [SpacetimeDB2.18.0 runtime](fixtures/platforms/spacetimedb-2.18.0-macos-arm64.json) is available locally at `build/tools/spacetimedb-2.18.0-aarch64-apple-darwin/`. Run `build/tools/spacetimedb-2.18.0-aarch64-apple-darwin/spacetimedb-cli --version`. The binaries stay outside Git and the system PATH. The [bounded local feasibility evaluation](docs/SPACETIMEDB_FEASIBILITY.md) is complete and defers adoption for the first demo; remote deployment/load/crash testing remains follow-up.
