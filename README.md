# Rithmatics

A first-person chalk-combat RPG inspired by Brandon Sanderson's *The Rithmatist*: draw geometric defenses with a tracked finger, command chalklings, and face persistent AI rivals and wild chalklings.

**Status: design phase.** The new Rust workspace and Godot client have not been implemented. The obsolete prototype has been removed; it remains available in Git history and is not a supported build path.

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

There are currently no supported root build, run, or test commands. Do not use the old prototype's Makefile or dependency versions to bootstrap the new application.

The first implementation milestone establishes the Rust workspace, pins a compatible Godot/gdext/toolchain tuple, and implements a minimal drawing scene with desktop pose replay and target-device export. At that point, document exact prerequisites, build/test commands, extension installation, and device launch steps here.

Develop headless geometry and state transitions independently of headset availability. Use recorded pose traces and canonical stroke fixtures. Keep Godot and backend concerns in their adapters. Validate localized breaches, chalk accounting, replay, and failure behavior before expanding content.

When contributing, update DESIGN.md for consequential design changes and keep this guide aligned. Report what was implemented, what was verified, and what still needs hardware or external services. Do not commit credentials, room scans, private player data, or generated build artifacts.

## Project and source material

This repository does not claim an official affiliation or permission to distribute the book's protected material. Canon verification, original game adaptations, generated extensions, and release planning are tracked separately in DESIGN.md. A repository/software license has not been selected for the new implementation.
