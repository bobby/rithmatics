# First playable demo implementation evidence

The [milestone](https://github.com/bobby/rithmatics/milestone/1) remains active. This is an evidence ledger, not a replacement for its acceptance criteria.

| Issue | Current evidence | Still required |
| --- | --- | --- |
| #1 rules | Provenance ledger, synthetic fixtures, explicit adaptation formulas | Canonical constructions/bind points, exact wave interactions |
| #2 workspace | Four active Rust crates compile; native Godot smoke completes draw/duel/win/rematch; Android ARM64 library builds | APK/export/runtime verification |
| #3 XR | Godot OpenXR hand-input adapter, manual plane, desktop input, isolated visual/headless normalized fingertip replay | Actual head/hand/device tests, plane/anchor providers, Quest/Aura export/install |
| #4 freehand | Core dropout/frame/jump tests, immediate preview, bounded chunks and interrupted-contact cancellation | Real tracking quality/comfort measurements |
| #5 geometry | Fitted circles, local defects, diameter support; headless invariance/invalid-input tests | Verified canonical complex construction and binding relationships |
| #6 integrity | Per-arc capacity/damage/material, local breach, repair retains damage | More intersection/degenerate fixtures and physical gap policy validation |
| #7 chalk | Streamed depletion/truncation, atomic chunk spending, fractional carry, retry protection, cancellation semantics, training refill | Bounded formulation schema and hardware loadout testing |
| #8 offense | Validated round/saw wave profiles; drawn moving scouts, endpoint binding, commands, repeated local bites, wave interception/contact combat; headless scenarios | Canonical interaction verification, richer Forbiddance/reflection behavior and hardware drawing playtests |
| #9 history | Checkpoint/tail recovery, archived receipts, stable event envelopes, validated upgrades, interruption and full-audit checks | User review/merge of #27; cross-target bit identity and unbounded retention remain outside this local task |
| #10 loop | Preparation/drawing/start/duel/outcome/rematch, concession/refill, before/after decisive breach replay | Manual/hardware playthrough, loadout UX and tracking-loss/presentation polish |
| #11 model jobs | Typed observations/jobs, durable outbox, separate HTTP worker, stale/duplicate/wrong-kind rejection, bounded retries/calls; recorded-contract/replay tests | Broader provider/failure/latency verification, money budgets and lesson semantic validation |
| #12 rival | Scripted baseline, persisted encounter facts/accepted model choice, real local chat dialogue/typed tactics; one clean realtime round→saw comparison across a changed defense | Progression, broader adaptive/character evaluation and dialogue lesson semantics |
| #13 SpacetimeDB | Not started | Bounded shared-core/transaction/subscription/restart feasibility spike |
| #14 world model | Replay trajectories available | Bounded evaluation and evidence-based go/defer decision |
| #15 release | Native extension loads; headless scene smoke passes | Full demo, hardware evidence, install artifacts/walkthrough, model-failure checks |

## Environment (2026-12-10)

Rust 1.99.0, godot crate/gdext 0.5.6 targeting Godot API 4.6, Godot 4.6.3 stable `7d41c59c4` and Homebrew Godot 4.7.2 stable `ed1daf0bf`, macOS ARM64. Both runtimes passed the initial native duel smoke. The expanded v2 scout/wave/replay/recovery smoke is validated with Homebrew Godot 4.7.2 separately below. Godot downloaded from its official GitHub release and checked against its published SHA-512 before execution. `glam` 0.34.3, `rapier3d` 0.36.1 (`enhanced-determinism`).

Native ARM64 extension builds with cargo-ndk and Android NDK 27.0.12077973. The shared core also passes `cargo check` for `wasm32-unknown-unknown`; this establishes compilation, not cross-platform determinism or SpacetimeDB compatibility. ADB reports no attached devices, so no Quest 3/Aura install/runtime validation has been performed.

The Rust suites pass across geometry/input, authority/persistence and model contracts/jobs; formatting, clippy and the native scene smoke also pass, including a fresh Godot extension import. A native rendered capture was inspected for board/control layout. No commercial model credentials have been requested or consumed, and no paid inference has been run. Installed local models have been evaluated with synthetic accepted encounter observations; see the separate local-rival evaluation report for measured quality/latency and prompt revisions. Implementation is published as stacked PRs #19–#22 above cleanup #18. Each PR was opened as a draft, then independently reviewed for simplification and correctness. All findings were addressed and independently re-reviewed. Current Linux CI and review readiness are reported on those PRs.

The streamed-input follow-up adds six core tests, three authority tests and a Godot smoke path for spending before completion and dropout cancellation. Independent review and platform checks for that follow-up are reported in its PR; hardware latency and comfort remain unmeasured.

The local-rival follow-up records eight real local game inferences from clean commit `a9526b0`, with exact requests, model digests, token counts and restart equality. R7B varied tactics but exceeded the two-second fallback; Phi was faster but repeated tactics and gave an awkward lesson. This evidence does not close the live-quality/realtime gate. See [recorded evaluations](LOCAL_RIVAL_EVALUATION.md).

The scheduling follow-up adds early, due-pinned tactical requests, a bounded per-turn fallback, ready-result holding and explicit model-disable cancellation. Nine targeted tests cover due/grace boundaries, pause, restart, stale construction/turns, failures, unavailable workers and pre-scheduling v3 replay. A wall-clock evaluation mode shares the native scheduling path; clean measured evidence is reported with that PR. Hardware timing and broader adaptive quality remain open.

Clean scheduling evidence from `e80e251` is stored in [the real-time artifact](../fixtures/ai/command-r7b-realtime-v3.json): both R7B results were ready before due tick 180, acted at ticks 183/184, and a stopped worker produced exactly one fallback at tick 300. Tactical time advanced with wall time; only post-action dialogue was paused. All three restarts matched. This proves local headless participation, not headset/network timing or complete rival progression.

The checkpoint follow-up adds storage-format-3 snapshots with command/event/tick cursors, immutable full-history archives, format-2 upgrade backups, tail-only restart, receipt indexing and explicit full audit. New tests cover snapshots with no-op IDs, pending strokes/jobs, migration of real model history, killed writers, pre-commit failure/orphan retry, post-rename uncertainty, integrity/version/platform rejection, event envelopes and the total retention budget. These checks do not prove cross-target bit identity or authenticate imported snapshots. See [local storage](LOCAL_STORAGE.md).

The clean `0d6a645` storage audit preserved a 51,696-byte real-model journal verbatim, kept stream identity stable across read-only opens/upgrade, and restored its 20-batch checkpoint with no tail re-decision while matching full replay. All 90 Rust tests, native smoke and Android/WASM compilation pass locally. Independent storage/authority reviews approved after identity, missing-audit-path and inherited-lock fixes. See [recorded upgrade audit](../fixtures/storage/checkpoint-upgrade.json).

The hardware-free replay follow-up sends versioned normalized fingertip fixtures through the native hand drawing/deposition path, with an isolated authority and a visible fingertip marker. Seven scenarios match full final snapshots between fast, 30 and 144 FPS playback. Malformed/missing inputs, failed expectations and authority rejection on lift/EOF/automatic/timed flush fail closed, including ordinary visual mode. This verifies local input/presentation cadence handling, not native joint/anchor conversion or physical tracking. See [replay commands and limitations](HARDWARE_FREE_VALIDATION.md).

The counterplay follow-up pins a disclosed rival profile for new native duels and preserves historical starts. A v4 local-model comparison correctly failed because both selected labels produced round waves. Its artifact is retained. The clean `65f5b09` v5 comparison uses an accepted prior-model-choice fact across the rematch and records actual round→saw effects for plain→braced defenses. Both results were ready before due tick 180; a stopped worker produced one bounded fallback. Three restarts match. One braced dialogue lesson implies an unsupported brace/scout interaction, so this is not a semantic-quality pass or completion of #12. See [profile contract and both evaluation artifacts](RIVAL_COUNTERPLAY.md).
