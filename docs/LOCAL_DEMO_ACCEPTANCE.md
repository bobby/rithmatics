# Local combat and scripted-loop acceptance

This audit covers [#6 integrity](https://github.com/bobby/rithmatics/issues/6), [#7 chalk](https://github.com/bobby/rithmatics/issues/7), [#8 offense](https://github.com/bobby/rithmatics/issues/8) and [#10 scripted encounter](https://github.com/bobby/rithmatics/issues/10). It addresses their implemented local scope. [#15](https://github.com/bobby/rithmatics/issues/15) still requires the actual Quest/Aura full-loop demonstrations, measured tracking/runtime behavior and live rival quality. Closing these feature issues does not complete that release gate.

All numerical rules below are pinned gameplay adaptations in [DEMO_RULES.md](DEMO_RULES.md), not newly verified book formulas. The broader canonical construction task remains separate.

## Integrity (#6)

| Acceptance criterion | Evidence |
| --- | --- |
| Inspectable local quality, supported capacity, material and damage; versioned functions | Protocol 2 / `demo-adaptation-v2` uses 48 arcs. [Arc inspection](ARC_INSPECTION.md) displays the accepted local fields in live and historical views. |
| Weak-arc breach preserves an undamaged stronger arc | `quality_identifies_local_flaw_and_damage_does_not_reduce_other_arcs` in [geometry/input tests](../crates/game_core/tests/geometry_and_input.rs) depletes the flawed arc and checks the opposite resistance. [Authority tests](../crates/state_local/tests/authority.rs) create an actual breach while at least 47 arcs remain undamaged. |
| Partial, closed and damage-breached defenses differ | Unfinished/invalid marks remain paid deposition without an active defense; only valid completion activates geometry. One depleted arc ends the adaptation's duel, with declared gap width `radius × TAU / 48`. [Streamed-input tests](../crates/game_core/tests/streamed_strokes.rs), geometry tests and [simple-boundary tests](../crates/game_core/tests/simple_boundary.rs) cover these states. This is the implemented connectivity policy, not physical/canonical gap validation. |
| Repair/retracing changes material without free damage reset | In-band repair adds bounded material and retains damage; off-band length provides no credit. [Repair regression tests](../crates/game_core/tests/review_regressions.rs) cover sampling invariance; native smoke and the walkthrough inspect material/damage before and after repair. |
| Spatial resolution, not scalar circle HP | Surface intersections select an arc; capacity/damage remain local. [Boundary/tangent authority tests](../crates/state_local/tests/impact_boundaries.rs) isolate selected arcs and paid misses. Player vitality is a separate field. |
| Replay explains repeated hits, boundaries, repair and degenerate geometry | Geometry, streamed-input and impact tests cover invalid shapes and repeated local damage. The before/after decisive-breach view reconstructs accepted events without inference. Checkpoint/full replay covers the resulting state. |

## Chalk (#7)

| Acceptance criterion | Evidence |
| --- | --- |
| Chunk charge and accepted input commit together | Declared ordinary chalk costs 1,000 units/meter, with cumulative fractional carry across at most 64 new points per chunk. [Streamed-authority tests](../crates/state_local/tests/streamed_strokes.rs) verify failure/retry/restart accounting; accepted events and projections use the local transaction boundary. |
| Defined exhaustion boundary, including a long stroke | Exhaustion clips the current segment and closes unfinished magic. Core/authority tests and the native loadout smoke check zero remaining chalk and no activated defense. |
| Duplicate, rejection and cancellation semantics | Rejected chunks are free; accepted deposition survives cancellation; duplicate IDs return receipts without charging twice. Streamed/core tests include chunk partitioning and interruption. |
| Separate HP; no additional magic or stamina pool | State and native UI expose player vitality separately from chalk. No mana/manna or required stamina field is introduced. |
| Ample training supply and loss/depletion recovery | Ordinary 20 m default plus 10 m/5 m practice choices; concede when exhausted, then refill/rematch. Native loadout, tracking and outcome smoke paths exercise the controls; the walkthrough exhausts/refills before combat. |
| Ordinary chalk plus bounded future-formulation schema | The [training-loadout contract](TRAINING_LOADOUT.md) uses closed `OrdinaryV1` and bounded supply enums, rejecting extra buff fields. [Core](../crates/game_core/tests/chalk_loadout.rs) and [authority](../crates/state_local/tests/chalk_loadout.rs) tests cover guards, decoding, duplicates, interrupted writes and persistence. New numeric buffs/recipes are not required by this issue. |

## Offense (#8)

| Acceptance criterion | Evidence |
| --- | --- |
| Drawn demo waves with readable trajectories and declared interactions | Native Round/Saw tools validate distinct sampled profiles and render traveling packets. [Wave geometry tests](../crates/game_core/tests/wave_geometry.rs) cover shape/rotation/sampling; the CounterplayV1 profile declares round 3-damage/30-tick and saw 4-damage/42-tick attacks. |
| One chalkling footprint, attack, binding and commands | A validated small closed scout outline defines its collision radius independently of art. Endpoint-bound guards, Attack and Hold use the documented adaptation. [Scout geometry](../crates/game_core/tests/scout_geometry.rs) and [combat tests](../crates/state_local/tests/scout_combat.rs) exercise creation, guards and orders. |
| Local offensive damage and defensive use | Moving scouts repeatedly bite one arc; guards intercept waves and fight enemy scouts before biting. Combat fixtures verify each interaction and prevent command-based cooldown resets. |
| Surface topology; appropriate Rapier use; art cannot change power | Core geometry owns circle intersections/topology; internal Rapier swept sphere queries handle moving-body contact. The retained validated outline/radius, health and rules determine strength. There is no generated-art collision override. |
| Fixed-step hits, misses/blocks, breaches and resource limits | Scout combat, boundary/tangent impacts, wave geometry, loadout and streamed-input tests cover the cases. Advance-batch invariance and checkpoint/restart replay are tested; fixed timestep alone is not claimed as universal determinism. |
| Unverified source behavior documented | Exact canonical binding, reflection and richer Forbiddance rules remain outside this minimal adaptation. See the source ledger and offensive recognition sections of DEMO_RULES.md. |

## Scripted encounter (#10)

| Acceptance criterion | Evidence |
| --- | --- |
| Launch, place a surface, learn controls, choose loadout, draw, duel, attack/repair, outcome and rematch | README instructions, manual virtual-slate placement controls, native smoke and the [sixteen-stage walkthrough](DESKTOP_WALKTHROUGH.md) exercise the existing scene and authoritative rules. Placement is manual virtual calibration, not automatic physical-plane discovery. |
| Distinct integrity, chalk and HP UI, with local weakness feedback | Native status shows chalk meters and HP; drawn arc appearance and optional read-only inspection show local resistance/damage. The walkthrough selects a weak arc and an actual damaged arc. Hardware readability remains untested. |
| Start/pause/loss/recovery and no exhaustion softlock | [Tracking recovery](TRACKING_RECOVERY.md) cancels contact and pauses until explicit Resume. Native smoke covers focus/input interruption, victory, concession and refill/rematch; exhaustion never disables concession. |
| Decisive geometric post-match inspection | Before/after review shows the accepted struck arc, resistance, damage and breach without mutating live state. Smoke/walkthrough verify both sides of the impact. |
| Desktop and target client share core rules; scene owns glue | Pointer/normalized fingertip paths submit the same core commands through the adapter/local authority. Android packages include the shared Rust extension; actual device tracking/runtime support remains unverified under #3/#15. |
| Save/relaunch preserves meaningful outcomes | The smoke runner now terminates the encounter process, starts a fresh Godot process and opens its isolated save through the native adapter. It compares the complete render snapshot and unchanged manifest bytes, including one earned win, studied bracing, paid rematch geometry/inventory and clean pending work. No replacement model output is requested. |

## Reproduce and limits

Close the laboratory before rebuilding. The strict smoke uses a temporary save; neither process opens the normal player save. The existing synthetic dialogue/review contract fixtures remain labeled fixtures, not live model-quality evidence.

```sh
python3 tools/build.py
python3 tools/smoke.py /opt/homebrew/bin/godot
python3 tools/test_walkthrough.py /opt/homebrew/bin/godot
```

The smoke must emit its twelve existing markers plus `RITHMATICS_PROCESS_RESTART_OK`, with no script errors. `reopen_probe.gd` is a test-only SceneTree entry point, not a new gameplay mode. Fresh-process restore verifies the native adapter/save boundary, not a visual or hardware relaunch, power-loss durability or cross-target migration. The walkthrough remains in memory; its capture is not retroactively relabeled as restart evidence.
