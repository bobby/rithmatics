# Rithmatics

A first-person chalk-combat RPG inspired by Brandon Sanderson's *The Rithmatist*: draw geometric defenses with a tracked finger, command chalklings, and face persistent AI rivals and wild chalklings.

**Status: implementation in progress.** The engine-independent Rust combat core is available. A local event-sourced authority now persists command/event batches and reconstructs post-match breach reviews. A separate model worker provides typed Jev decisions and chat-compatible dialogue; the Godot scene follows in the next stack layer. The obsolete prototype remains available in Git history.

## Start here

- [DESIGN.md](DESIGN.md) is the authoritative game and technical design. It distinguishes decisions, proposals, and unresolved questions.
- [AGENTS.md](AGENTS.md) gives instructions for agent development sessions.

## Core ideas

- Circle integrity comes from geometric analysis and damage to specific parts of the defense.
- Chalk supply is the magic resource. Buy or craft supplies before venturing beyond safe areas; formulations may carry tactical tradeoffs.
- Player HP is separate from chalk and circle integrity.
- Freehand drawing is a skill; tracking noise and tracking loss must be handled explicitly.
- Real models drive dialogue, memories, decisions, planning, art, and evaluated new combinations of the rules.
- Begin with one persistent AI rival, then add co-located PvP and cooperative wild-chalkling encounters.

## Technical direction

Godot 4 with godot-rust (`gdext`), organized into three layers:

| Layer | Owns |
| --- | --- |
| Engine adapter | XR/platform input normalization, Godot lifecycle, scene updates, presentation |
| Pure Rust game core | Geometry, `glam` math, `rapier3d` physics, rules, state transitions, AI/plugin contracts |
| State and multiplayer | Local/remote authority, persistence, events, synchronization, external workers |

The core has zero engine or backend SDK dependencies. SpacetimeDB is a candidate remote backend. Domain events support replay and persistent relationships; CRDTs support collaborative planning/editing where appropriate. WASM plugins are planned for user and model-generated extensibility; runtime selection remains open.

Targets, in order:

1. Android XR/XREAL Aura and Quest/Quest 3.
2. Steam Frame and tethered display glasses, with capabilities checked per device.
3. Apple Vision Pro through the Godot visionOS path.

Platform APIs differ. OpenXR support alone does not guarantee hand joints, planes, anchors, scene meshes, or a working gdext export. See the device matrix in DESIGN.md.

## Development

Use Rust **1.99.0**, pinned by `rust-toolchain.toml`. The workspace contains `game_core` and `state_local`; the core has no engine or backend SDK dependencies.

```sh
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The local authority deduplicates commands, validates actors/revisions, commits a synced temporary journal before changing memory, replays accepted events, and mirrors durable AI jobs for a separate future worker. This correctness-first journal is for short local sessions; snapshots/compaction and legacy migrations remain incomplete.

The core includes normalized finger/surface input, local geometric circle integrity, chalk accounting, validated wave profiles, scout movement/binding/combat, and typed commands/events/model contracts. Numeric formulas and diameter binding are explicitly demo adaptations; exact source rules remain under verification. `fixtures/strokes.json` contains original synthetic drawing examples.

Develop headless geometry and state transitions independently of headset availability. Use recorded pose traces and canonical stroke fixtures. Keep Godot and backend concerns in their adapters. Validate localized breaches, chalk accounting, replay, and failure behavior before expanding content.

When contributing, update DESIGN.md for consequential design changes and keep this guide aligned. Report what was implemented, what was verified, and what still needs hardware or external services. Do not commit credentials, room scans, private player data, or generated build artifacts.

## Project and source material

This repository does not claim an official affiliation or permission to distribute the book's protected material. Canon verification, original game adaptations, generated extensions, and release planning are tracked separately in DESIGN.md. A repository/software license has not been selected for the new implementation.

## Separate model worker

The `ai_worker` process reads durable `*.request.json` jobs mirrored by `LocalAuthority::sync_ai`, writes bounded versioned results, and keeps provider credentials outside the core/client. Set these variables only in the worker terminal:

- `RITHMATICS_LLM_URL`, `RITHMATICS_LLM_MODEL`, `RITHMATICS_LLM_API_KEY` for a chat-completions-compatible dialogue endpoint.
- `TYPESAFE_MODEL` and `TYPESAFE_API_KEY` for typed decisions.
- Optional `TYPESAFE_ENDPOINT`, default `https://api.typesafe.ai/v1/systemone`.

```sh
cargo run --locked -p ai_worker -- --watch '/absolute/path/to/history.ai'
```

The worker reserves at most 24 calls per spool and two attempts per job, with an eight-second HTTP timeout and a one-hour watch limit. Tests use synthetic recorded contracts and make no live calls. Real inference requires explicitly configured credentials and may incur charges. Token usage is recorded, but a dollar-based spending cap and live provider/quality verification are pending. See the [TypeSafe System One API](https://docs.typesafe.ai/api/system-one).
