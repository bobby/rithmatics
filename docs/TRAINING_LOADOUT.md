# Training chalk loadout

This implements the ordinary-chalk preparation choice for issues #7 and #10. It is a gameplay adaptation, not a canonical chalk recipe or a crafting economy.

Before drawing, choose ordinary chalk with an ample 20 m, standard 10 m or focused 5 m training supply. These correspond to 20,000, 10,000 and 5,000 inventory units at the existing 1,000 units per meter. All three use identical drawing costs, geometric resistance and chalkling rules. Ample remains the default. Lower amounts are optional practice constraints; they do not give a combat buff.

`SelectTrainingLoadout { loadout: { formulation: OrdinaryV1, supply: Ample | Standard | Focused } }` is player-only and accepted only in empty preparation: no pending stroke, deposited mark, defense or scouts. Choosing after paid/cancelled/invalid drawing is rejected without changing supplies. Use Rematch to clear preparation first. Choosing the same loadout again is a no-op; duplicate command IDs return the original receipt and cannot refill spent chalk.

Selection and initial supply commit in one event batch. Drawing a defense consumes that supply before combat; Begin duel does not refund it. Existing streamed fractional charging, exhaustion clipping and cancellation rules remain unchanged. Refill is unavailable during a duel. Outside combat it restores the selected amount, retaining deposited marks. Rematch clears the arena and restores the selected amount. HP, rival supplies, progression and remembered outcomes retain their existing rules. A depleted player can concede, refill and rematch.

The closed, versioned formulation identifier is `OrdinaryV1`. Unknown formulations, arbitrary supply amounts and extra buff fields are rejected by decoding; generated text cannot install chalk properties. Further formulations require explicit versioned definitions, bounded property validation and interaction tests. Numeric buffs, shops and crafting are not implemented.

## Persistence and compatibility

`training_loadout` is optional state, omitted when absent. Existing histories retain their original 20,000-unit refill/rematch behavior and request bodies. Existing command/event variants are unchanged. The new command/event are additive to protocol v2; older executables cannot read histories containing them. Selection survives checkpoint, restart and full command re-decision. No history is rewritten or auto-enrolled in a loadout.

## Validation

Core scenarios check chosen-supply exhaustion, clipped marks, refill/rematch, no start refund, actor/phase/deposition guards and strict schema decoding. The local-authority test covers interrupted commit, duplicate selection after spending, checkpoint/reopen and full replay. Native smoke exercises the actual selector, invalid indices, exhaustion, disabled selection, refill and retained rematch choice; strict smoke requires `RITHMATICS_LOADOUT_OK` alongside existing markers. Hardware usability remains untested.

Local verification on macOS ARM64 (Godot 4.7.2, Rust 1.99.0): all 136 workspace tests, formatting and clippy pass. Rebuilt strict smoke prints all five required markers. Seven pose scenarios match fast/30/144 FPS snapshots; 16 negative runs fail closed. Pure-core WASM compilation passes. A synthetic desktop capture confirms the selector fits the current layout. Independent core/authority and client simplification/code reviews approved. None of this establishes headset usability or device exports.
