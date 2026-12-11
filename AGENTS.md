# Agent development instructions

## Read first

Read DESIGN.md for authoritative game and technical decisions, then README.md for current setup/status. User instructions take precedence. Keep both documents accurate when implementation changes the project state. Mark proposals and unverified platform/canon claims explicitly.

For source diagrams, use docs/DIAGRAM_REFERENCES.md and the owner-downloaded JPGs in docs/the-rithmatist-interior-art_files/. Open the JPGs directly; do not read the saved HTML archive or depend on remote gallery access.

Read docs/SOURCE_BINDINGS.md before changing binding geometry. Keep opt-in two-/four-/six-point topology, numerical recognition/weakening adaptations and the legacy diameter-brace profile distinct. Preserve raw strokes, pinned node/arc relationships, old request bytes and old history decisions.

The obsolete prototype has been removed from the working tree and remains in Git history. Do not derive architecture, dependency versions, build commands, tests, or migration requirements from it. Do not restore it unless requested. Preserve unrelated user changes.

## Settled scope

- Rust, Godot 4, and godot-rust GDExtension (`gdext`). Do not reopen Bevy/Zig selection without a concrete blocker or user direction.
- Three layers: engine adapter; pure Rust core; state management and multiplayer.
- `glam` math at core boundaries; `rapier3d` where physical simulation is appropriate.
- Finger-tracked freehand chalk drawing. Geometric circle integrity plus local damage is the primary combat mechanic.
- Chalk supply equals the magic resource. Do not introduce a separate mana/manna pool. HP is separate; stamina is not an initial requirement.
- Persistent AI rival first, then co-located PvP and cooperative combat. Wild chalklings need not use defensive circles.
- Targets: Android XR/Aura and Quest 3; then Steam Frame/tethered display glasses; then Vision Pro.

## Architecture boundaries

- Keep game_core free of Godot, OpenXR, SpacetimeDB SDK types, provider HTTP clients, filesystem/network I/O, and implicit wall-clock reads. It must be headless.
- Core owns rules and typed interfaces. Adapters/backends depend inward; never create circular dependencies.
- Normalize poses, timestamps, units, coordinate frames, tracking validity, and capabilities at the engine boundary. Tracking dropout must not join unrelated points.
- Keep Godot scene/resource ownership and platform-native handles in the adapter. Vision Pro is not assumed to use OpenXR. Do not run a competing raw XR session alongside Godot.
- Keep Rapier/nalgebra types internal to physics; expose domain/glam values. Geometry/topology, rather than a rigid-body approximation, determines circle integrity.
- SpacetimeDB 2.18.0 has a bounded local feasibility probe under experiments/spacetimedb; adoption is deferred for the first demo (docs/SPACETIMEDB_FEASIBILITY.md). Keep it a candidate for remote authority. Its commit log is not the application domain history, and its WASM module does not imply dynamic nested-plugin support.
- Keep actual provider calls and plugin execution hosts outside deterministic core logic. Core validates their proposals.

## State, generation, and multiplayer

- Validate commands authoritatively. Append accepted events and update projections atomically. Deduplicate command IDs, inventory charges, AI results, and rewards.
- Live strokes use ordered chunks of at most 64 new points and 4,096 total points. Carry cumulative fractional cost across chunks; rejected chunks are free, previously deposited chalk is not refunded on cancellation. Never bridge a tracking interruption or restarted contact; activate geometry only on completion.
- Preserve per-encounter order, schema/rules/artifact versions, replay inputs, and snapshot/cursor consistency. Inject clocks, seeds, and external outcomes.
- Local storage format 3 is separate from domain protocol v2. Copy the save and its `.history/` directory together. Checkpoints include command-batch count as well as event sequence; no-op receipts cannot disappear. Use `journal_audit` for full command re-decision. Preserve immutable archives and stop after an uncertain commit until reopen.
- Use CRDTs where concurrent editing benefits from convergence. Do not replace combat ordering, inventory validation, or authoritative damage with last-writer-wins merging.
- Model dialogue/memory must be grounded in accepted events. Keep observed facts, beliefs, and hypotheses distinguishable.
- Pin generated artifacts/rules for encounters. Generated code is untrusted: bounded WASM/declarative capabilities, validated outputs, and declared fallbacks. Never load generated native code directly.
- Do not silently add new combat rules or permanent penalties during an ordinary encounter. Preserve readable counterplay and accurate drawing feedback.
- Keep source rules, gameplay adaptations, logical extensions, and experiments labeled separately. Do not invent canonical formulas or copy substantial source material.

## Pull request workflow

Work using GitHub pull requests. Each pull request should full resolve (with an issue link for auto-close) one or more issues. It is costly in terms of CI and human review to open large numbers of pull requests against a single issue.

Stack pull requests wherever practical and use `gh stack` to rebase these stacks when necessary.

Open each PR as a draft before running an independent agent simplification and code review. Once review findings are addressed, mark the PR as ready for the user's review and merge.

## Working and validation

A new workspace and native Godot laboratory exist. Use README.md for pinned versions, commands, saves and the separate model worker. Read docs/IMPLEMENTATION_STATUS.md and docs/DEMO_RULES.md to distinguish verified foundations, unverified adaptations and remaining milestone criteria. Do not bootstrap from the historical prototype or close issues based on development proxies.

Implement the smallest milestone that validates the current uncertainty. Use headless stroke/geometry fixtures and pose replay before requiring hardware. Pin compatible versions rather than assuming the latest versions interoperate.

For gameplay changes, prioritize meaningful checks of geometry, local breaches/repair, chalk conservation/exhaustion, input ordering, and replay. Backend changes need relevant duplicate/reconnect/authorization/atomicity checks. Plugins need budget/trap/invalid-output checks. Documentation-only edits need consistency, links, and diff review rather than invented runtime test results.

Run formatting, targeted tests and relevant lint/build checks using documented commands. The full suite is `cargo test --workspace --locked`; default members omit worker tests. Rebuild the extension before Godot smoke tests; require RITHMATICS_SMOKE_OK without script errors. Broaden testing when findings justify it. Cross-platform determinism requires explicit evidence; fixed timesteps alone are insufficient. Report hardware tests as unrun when the device/runtime is unavailable.

Do not introduce unsolicited architectural infrastructure, empty crates, commercial SDK dependencies, cloud deployments, paid model jobs, or purchases. Routine reversible implementation work within the requested scope does not need additional confirmation. Preserve secrets and private camera/room/location/player data.

Finish with a concise account of changes, validation performed, and material remaining limitations. Follow the pull request workflow above for commits and publication. Leave merging to the user unless explicitly authorized otherwise.
