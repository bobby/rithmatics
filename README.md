# Rithmatics

A first-person chalk-combat RPG inspired by Brandon Sanderson's *The Rithmatist*: draw geometric defenses with a tracked finger, command chalklings, and face persistent AI rivals and wild chalklings.

**Status: implementation in progress.** A native Godot chalk laboratory and headless Rust combat/state tests are available. The [local adaptation and scripted loop](docs/LOCAL_DEMO_ACCEPTANCE.md) cover the minimal integrity/chalk/offense features. The milestone is incomplete: live-model quality and Quest/Aura validation still need evidence; broader canonical constructions remain unresolved. See [implementation status](docs/IMPLEMENTATION_STATUS.md). The obsolete prototype has been removed; it remains available in Git history.

## Start here

- [DESIGN.md](DESIGN.md) is the authoritative game and technical design. It distinguishes decisions, proposals, and unresolved questions.
- [AGENTS.md](AGENTS.md) gives instructions for agent development sessions.
- [Demo rules](docs/DEMO_RULES.md) separates checked source concepts from implemented adaptations and remaining canon questions.

## Play on macOS

### Open the built app

Open **Rithmatics.app** in Finder. On this checkout, the default build location is:

```sh
open "build/exports/macos-model-demo/Rithmatics Local Demo/Rithmatics.app"
```

For a ZIP build, extract it and open the app inside. The Apple Silicon bundle contains Godot, the Rust extension and its model worker; no installed Godot/Rust, separate worker terminal or local model server is needed for the default hosted Snap/Savant profile. The app starts and supervises the worker, enables model tactics and offers accepted-history post-duel dialogue. Closing the app stops its worker. Gameplay saves automatically; reopening an active training session waits for **Resume**.

**One-time AI setup:** the app reads private settings from `~/Library/Application Support/Rithmatics Local Demo/models.json`. On this Mac, copy only the existing SubQ key from the ignored repository env file:

```sh
python3 tools/configure_macos_models.py --from-env .env
```

The helper creates a user-only file and refuses to overwrite existing settings. Credentials stay outside the app/ZIP. If configuration is missing, a worker stops, or the saved call limit is exhausted, the app reports it; use **Reconnect AI** after resolving the cause. Scripted play remains available. Model requests can incur charges: the existing limits are 24 physical attempts per save spool, two attempts/job and one hour per worker session; reopening never resets spent calls. No inference is needed merely to reach Practice, but accepted pending jobs can resume when the worker starts.

### Build a fresh app

Use the pinned Rust/Godot toolchain and verified export template described in [macOS packaging](docs/MACOS_EXPORT.md). From the repository root:

```sh
python3 tools/export_macos.py \
  --template /tmp/rithmatics-godot-export-4.7.2/macos.zip \
  --output build/exports/macos-model-demo \
  --rendered-walkthrough
```

The output directory must be new. The helper builds, signs, packages and verifies the app; `RITHMATICS_MACOS_EXPORT_OK` confirms completion. It uses local mock providers for validation, never your credentials. This is an ad-hoc signed development app, not notarized. Older ZIPs retain their shipped startup behavior; rebuild for managed models. [Development](#development) below covers the Godot CLI and headless checks.

### Draw, duel, learn, rematch

1. **Practice (green)** is safe. Choose chalk supply/Circle rules before drawing. Hold the left mouse button (physical trackpad click) and drag a closed circle around the near cross; release to finish. Practice can be reset freely.
2. **Start duel** clears practice marks, refills training chalk and starts **Preparation (amber)**. Draw a new defense before the 30-second countdown reaches zero. Choose a longer duration beforehand if needed; **Reduce motion** disables the final-five pulse. Missing a valid circle offers retry/practice without a loss.
3. **Your turn (red):** use one successful repair, wave, chalkling or unlocked construction/order, then **End turn** (Space), or Pass. Round waves are smooth alternating curves; saw waves are zigzags toward Sera's far circle. Invalid marks cost chalk but let you retry. Take your time: nothing attacks while you draw or think.
4. Each action/pass gets two seconds of animated combat, then **Sera's turn**. Drawing is blocked while she chooses one move; its target and accepted local damage appear on screen. Control returns after her resolution. **Inspect circle arcs** exposes quality/capacity/damage without spending chalk.
5. A local breach ends the duel. Review the hit and **Study** an earned breach to unlock diameter bracing. **Rematch** starts preparation and keeps learned progress/rival history. Concession grants no Study reward. **Practice** returns to safe drawing.

Only phase-relevant tools/actions appear. Focus loss/suspension pauses the countdown/combat and cancels contact; **Resume** explicitly after returning. Reopening an active training save also requires Resume. See the [turn rules and compatibility profile](docs/TRAINING_LIFECYCLE.md).
| Control | Action |
| --- | --- |
| **1–8** or tool dropdown | Circle, Brace, Repair, Round wave, Saw wave, Chalkling, Erase, Binding tether |
| **2 · Brace** | Once unlocked in the training profile, draw a straight diameter through the center between opposite circle edges. |
| **6 · Chalkling** | Draw a small closed diamond near your circle. In the training profile, a brace endpoint binds it as a guard. |
| **7 · Erase** | During preparation, draw a short stroke to erase the whole defense; spent chalk is not refunded. |
| **8 · Binding tether** | In a binding profile, connect a circle point to a scout's outline. First valid tether fixes rotation; blue guides add no chalk/support. |
| **A / H** or sidebar buttons | Release scouts to attack / hold position; Hold also releases bindings. |
| **Esc** | Cancel unfinished drawing; already deposited chalk stays spent. |

Bracing starts locked for new apprentices and is unavailable in binding profiles. **Erase** is a practice/preparation tool. Invalid drawn geometry still costs deposited chalk. Focus loss cancels a stroke and pauses an active duel; click **Resume** after returning. If a save/storage error stops play, close and reopen rather than deleting the save.

### Try the XR-style interface without a headset

These developer previews require the extension build/import in [Development](#development). Run **one command at a time**; close its window before trying another:

```sh
# Interactive world-space sidebar/slate; mouse operates the controls:
godot --path godot --xr-mode off -- --spatial-menu-preview
# Watch a recorded synthetic fingertip draw a circle; controls are disabled:
godot --path godot --xr-mode off -- --pose-replay="$PWD/fixtures/poses/circle.json"
# Watch the complete scripted practice loop, including breach/study/rematch:
godot --path godot --xr-mode off --fixed-fps 30 -- --walkthrough
```

These modes use isolated temporary state, leave your ordinary save untouched and make no model calls. They exercise presentation and input interpretation, not physical hand tracking. Details: [spatial controls](docs/SPATIAL_CONTROLS.md), [pose replay](docs/HARDWARE_FREE_VALIDATION.md), [walkthrough](docs/DESKTOP_WALKTHROUGH.md).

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

The new lifecycle smoke also requires `RITHMATICS_TRAINING_OK`. For a strict import-and-smoke check, run `python3 tools/smoke.py /opt/homebrew/bin/godot` (adjust the executable path on other systems).

The smoke test must print `RITHMATICS_SMOKE_OK` and `RITHMATICS_LOADOUT_OK` / `RITHMATICS_SIMPLE_BOUNDARY_OK` / `RITHMATICS_SPATIAL_MENU_OK` / `RITHMATICS_TRACKING_PAUSE_OK` / `RITHMATICS_ARC_INSPECTION_OK` / `RITHMATICS_SLATE_PLACEMENT_OK` / `RITHMATICS_DIALOGUE_RECOVERY_OK` / `RITHMATICS_ENGAGEMENT_OK` (the strict helper also requires the progression and dialogue markers). Godot can return zero despite script errors, so inspect output as well as exit status.

The [play guide](#play-on-macos) covers the laboratory controls. Detailed contracts: [circle bindings](docs/SOURCE_BINDINGS.md), [arc inspection](docs/ARC_INSPECTION.md), [progression](docs/PROGRESSION.md), [chalk supplies](docs/TRAINING_LOADOUT.md), [wave/scout combat](docs/DEMO_RULES.md), [rival counterplay](docs/RIVAL_COUNTERPLAY.md), [boundary validation](docs/SIMPLE_BOUNDARY.md), and [tracking recovery](docs/TRACKING_RECOVERY.md). Recognition thresholds and combat formulas are explicit demo adaptations; device tracking remains unmeasured.

For opt-in [accepted-history conversations](docs/RIVAL_CONVERSATION.md), rebuild and launch `godot --path godot --xr-mode off -- --rival-conversation`. After a duel, **Reflect with Sera** selects an actual outcome/Study source; during preparation, **Plan rematch with Sera** connects it to the next duel. Current phase/pause state is explicit. Requires the separately configured worker for live replies; synthetic smoke and a bounded native hosted session pass; four generated lines were inspected, while broader semantic quality and hardware usability remain unverified. These conversation experiments select the preserved real-time laboratory/save profile; the ordinary default is now separate turn-based training. A [fresh Apple Silicon package](docs/MACOS_EXPORT.md#recorded-rival-conversation-artifact) includes this mode without a development toolchain.

For a repeatable, credential-free [native scene + HTTP worker session](docs/NATIVE_PROVIDER_SESSION.md), run `python3 tools/validate_native_session.py --output build/evaluations/native-session-1` after building the extension and `cargo build -p ai_worker --locked`. It uses a fresh save and synthetic loopback responses; it makes no hosted calls.

The completed [native hosted assessment](docs/NATIVE_RIVAL_ASSESSMENT.md#actual-result-and-decision) records 12 requests, four approved lines and on-time round→saw counterplay across a rematch. Its allowance is closed. Offline preparation/mocks remain available; further hosted execution needs a fresh approved scope.

## Saves and model worker

The packaged app starts its embedded worker automatically using private `models.json`; its save profile is **Rithmatics Local Demo**, separate from the Godot development profile. Snap/Savant is the app's default configured pair; endpoint overrides use the same configuration names below as string-valued JSON fields. Omit `SUBQ_API_KEY` when supplying another provider. Custom local model servers must already be running. The remaining terminal commands describe manual development workers, not normal app launch.

The [completed SubQ assessment](docs/SUBQ_EVALUATION.md) records fast legal Snap choices and working Savant dialogue/memory, plus fresh grounding/ownership failures that prevent semantic-quality promotion. Native defaults and ordinary worker settings remain unchanged.

An opt-in [compact spatial tactic format](docs/COMPACT_SPATIAL_TACTICS.md) retains every v11 visible geometry value while reducing the four measured request bodies by roughly 36–45%. The first local v12 request timed out and no result was accepted; the preserved real-time laboratory retains v5 tactics; ordinary training uses its own version. Smaller inputs alone do not establish faster or better model decisions.

The [short-output local review diagnostic](docs/LOCAL_BOOLEAN_REVIEW.md) uses the existing Bonsai model and four boolean judgments. Its clean nine-request run still falsely approved three unsupported replies; it is research only and does not change native dialogue or review defaults.

New **Ask Sera** requests use [reviewed dialogue](docs/REVIEWED_DIALOGUE.md): generation and semantic review are separate durable model jobs, and only an approved lesson is displayed. One rejected draft can be revised and reviewed again. `RITHMATICS_REVIEW_MODEL` optionally selects another chat model at the same endpoint; the default is the generation model. Model review is fallible; the current local reviewers fail the recorded semantic corpus, so this path remains experimental. Use `--review-corpus` or `--reviewed-dialogue` with the local evaluation helper for the new benchmark paths.

**Ask Sera** now uses [guided dialogue](docs/GUIDED_DIALOGUE.md): the model writes fresh prose grounded in an accepted observation and an applicable training-rule ID. The referenced rule appears under the response. New teaching contexts exclude locked bracing and unavailable study actions; generated prose still needs semantic evaluation. Historical jobs and tactical prompts retain their versions. Use `python3 tools/evaluate_local_rival.py --dialogue-only --output /tmp/rithmatics-guided-dialogue` for the separate nine-context local-model evaluation.

Ordinary turn-based history lives at `user://training-history-v1.json`, with sibling `training-history-v1.ai/` and `training-history-v1.json.history/`. Existing real-time histories use a separate profile: launch with `--legacy-realtime` to keep playing them; progression is not automatically migrated. All following storage guarantees apply to both profiles.

Legacy history lives at `user://demo-history-v2.json` in Godot's application user-data directory. The scene refuses gameplay if the save cannot open, preserving existing data. Only one writer can hold its lock. The OS releases journal and worker locks automatically when their processes exit or crash. Lock files may remain; do not delete a live lock file to force access. Keep the history and sibling `demo-history-v2.ai/` together; never copy results into an unrelated save. The v2 ruleset introduces real scouts and waveform validation. Streamed commands are an additive v2 protocol extension: older v2 journals still replay, while older executables cannot read histories containing the new command variants. Restart cancels any recovered unfinished contact without refunding accepted chalk. Prior v1 journals remain at their original filename; they are not silently reinterpreted, overwritten or migrated. The local store now checkpoints every 128 accepted command batches and keeps the recent tail in a checksum-protected storage-format-3 manifest. Full immutable history and a verbatim v2 upgrade backup live in the sibling `demo-history-v2.json.history/` directory. Keep that directory with the save. Existing v2 history is validated on open and upgraded only on an accepted write or explicit checkpoint; older executables cannot read the new container. Prior v1 magic rules are still not migrated. The combined referenced history plus manifest is limited to 64 MiB; nothing is automatically deleted. See [local storage](docs/LOCAL_STORAGE.md) for recovery, audit, platform and retention details.

After closing the game, audit a save by re-deciding its full history without model calls:

```sh
cargo run --locked -p state_local --example journal_audit -- '/absolute/path/to/training-history-v1.json'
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
cargo run --locked -p ai_worker -- --watch '/absolute/path/to/training-history-v1.ai'
```

After an outcome, click **Ask Sera** for experimental dialogue; turn-time teaching is deferred. Enable the model-sidecar checkbox for tactics. The worker reserves at most 24 calls per spool and two attempts per job, with generic eight-second HTTP timeouts (12 seconds for evidence reviews) and a one-hour watch limit. The explicit experimental Snap/Savant profile uses a 45-second timeout for chat. In ordinary training, turn-versioned jobs wait at least 1.5 seconds including inference; at 10 seconds an absent result expires and a scripted move acts once, with physics frozen throughout. Explicit failure uses the baseline after the same minimum wait. See [training scheduling](docs/TRAINING_LIFECYCLE.md#rival-contract). The following describes the preserved real-time laboratory only: tactical jobs are requested up to three simulated seconds before an attack is due, held until that turn, and validated again on application. Inference never advances attack timing. A missing result falls back at the first scheduler poll at least two simulated seconds after the due tick; an explicitly failed job uses the baseline when the turn is due. One failed attempt cannot repeatedly requeue the same turn. Disabling model tactics or reopening with the default disabled setting cancels pending tactical requests. Wrong-kind, duplicate and stale results cannot act or spend chalk; accepted outputs are replayed without provider calls.

Provider use may incur charges. Tests and launching Godot alone make no live calls. Normal tests use synthetic contracts. Opt-in local model evaluation uses real inference; see [local rival evaluation](docs/LOCAL_RIVAL_EVALUATION.md) for procedure, evidence and quality limitations. Token usage is recorded, but a dollar-based spending cap is not implemented. The file sidecar is single-user development transport, not the production multiplayer boundary. It contains visible combat observations/results, not credentials or camera footage. References: [System One API](https://docs.typesafe.ai/api/system-one), [Choice](https://docs.typesafe.ai/primitives/choice).

For an already downloaded local Ollama model, set the worker terminal variables to the loopback endpoint (the key value is ignored by Ollama):

```sh
export RITHMATICS_LLM_URL=http://127.0.0.1:11434/v1/chat/completions
export RITHMATICS_LLM_MODEL=command-r7b:latest
export RITHMATICS_LLM_PROVIDER_ID=ollama-local
export RITHMATICS_LLM_API_KEY=ignored-local
export RITHMATICS_TACTIC_PROVIDER=chat
cargo run --locked -p ai_worker -- --watch '/absolute/path/to/training-history-v1.ai'
```

No TypeSafe credentials are needed for this mode. The optional evaluation command `python3 tools/evaluate_local_rival.py --output /tmp/rithmatics-local-eval` uses a fresh synthetic encounter journal, four real local model jobs plus one warmup, then validates acceptance and restart/replay. It refuses cloud tags and downloads. It is separate from tests and CI. Use a fresh output directory for each run; model tags/digests and exact requests are recorded.

Add `--realtime` to the local evaluation command to advance combat with wall time while the worker infers, then stop that worker and verify one bounded fallback. This mode currently requires a POSIX host and isolates/kills its worker process group on timeout. It uses the same core/authority scheduler as Godot; it remains a headless benchmark rather than a headset playtest.

Add `--counterplay` to evaluate the new profile with sera-v5. Its report records actual projectile/scout effects and fails if the plain/braced cases do not produce different effects. Omit it to retain the legacy evaluation path.

## XR development

Opt-in [local session diagnostics](docs/SESSION_DIAGNOSTICS.md) collect bounded aggregate process-frame timing and input-interruption counters. They are disabled by default, contain no poses/camera/room data and do not measure end-to-end latency or establish hardware support.

For repeatable development without a headset, use [hardware-free validation and pose replay](docs/HARDWARE_FREE_VALIDATION.md). After rebuilding the extension, run `python3 tools/test_pose_replay.py /opt/homebrew/bin/godot`, or view the synthetic trace with `godot --path godot -- --pose-replay="$PWD/fixtures/poses/circle.json"`. Replay uses isolated training state and the real fingertip/deposition path. Run `python3 tools/test_combat_pose_replay.py /opt/homebrew/bin/godot` for synthetic wave/scout/repair and interrupted-combat traces at fast/30/144 FPS. Meta XR Simulator is the first candidate for runtime simulation; project integration remains unverified. Google's Android XR Emulator does not support Godot/OpenXR apps.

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

The opt-in [dialogue evidence contract](docs/DIALOGUE_EVIDENCE.md) exposes actual supported arcs and explicitly Player-owned progression. Fresh offline diagnostics preserve historical prompts; no model-quality or default promotion is claimed.

The [fresh 46-call support/ownership test](docs/DIALOGUE_EVIDENCE.md#actual-result-and-decision) records 23/24 authored Snap matches and nine approved/replayed chains, but an approved two-arc error, false memory causality and long-history failures still prevent model/default promotion.

Opt-in [future brace rules and accepted rival memory](docs/GROUNDED_RIVAL_MEMORY.md) make construction footprints explicit and compute compact memory from accepted events. Native model defaults remain unchanged. The standalone prose-only narrator remains a research API; the experimental native v15 teaching chain below consumes the same accepted memory query.

For an opt-in desktop path with accepted campaign memory and the explicit Snap/Savant worker profile, see [experimental native campaign dialogue](docs/NATIVE_CAMPAIGN_DIALOGUE.md). Launch with `-- --campaign-dialogue`; ordinary defaults remain unchanged. Compatibility is tested with synthetic responses; fresh live quality and hardware validation remain open.

The approved [v15 campaign assessment](docs/CAMPAIGN_EVALUATION.md#actual-result-and-decision) completed 26 requests: all 16 authored labels matched and three of four fresh dialogue chains were approved. Novice replies were withheld twice; temporal ambiguity and mostly generic guidance leave specific campaign recall unproven. Its allowance is closed; native defaults and hardware gates remain unchanged.
