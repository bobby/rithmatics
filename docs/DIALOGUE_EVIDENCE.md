# Versioned dialogue support and ownership evidence

Issue [#75](https://github.com/bobby/rithmatics/issues/75) addresses the observation gaps found in the [SubQ assessment](SUBQ_EVALUATION.md). Opt-in **sera-v13** generation and **sera-review-v5** review use **dialogue-evidence-v1**. Native Ask Sera stays v8/review-v2; no provider/default or semantic-quality promotion is implied.

## What is established

`DialogueContext.evidence.player_circle` is null when Player has no active ward. Otherwise it identifies Player as owner, the arc count and the exact sorted indices whose current `ArcIntegrity.support` is positive. An empty list means an active ward with no construction support. The training adaptation currently supports neighboring arcs around a diameter's endpoints; the projection reads actual values rather than assuming two IDs. Material, damage, guards, guide lines, support magnitude and total resistance are separate concepts. Supported arcs can still be damaged or breached. No geometry, strength formula or canon claim changes.

`evidence.player_progression` identifies **Player** as the owner and distinguishes:

- `Locked`: no accepted Study unlock has taught the training technique.
- `Learned`: retains the accepted `BreachLesson` source: encounter, winner and breached arc.
- `UnrestrictedLegacy`: old training access without an observed learning event.

The separate `diameter_bracing_tool_available` value includes both progression and the current circle profile. Learning a training technique does not permit physical diameters in source-binding profiles. Sera/Rival's progression is **unknown**, not false. The speech perspective remains Sera speaking to Player: I/me/my refers to Rival and you/your to Player.

Typed evidence and corresponding fact/invariant text reach generation, focused chat review and atomic review. Rejected drafts retain the v13/v5 chain on revision. Authoritative stale-context comparison includes this evidence; rotating a brace can invalidate a pending result even when the old context's brace count and weak arc are unchanged. Approved `DialogueSource` captures the evidence used for its approval, rather than recomputing it after later gameplay. The native source readout labels these values “At approval”; historical sources keep their existing rule-only readout.

## Memory projection v2

The existing `subq_eval memory` command, its unqualified fields and historical results remain unchanged. New **`memory-owned-v2`** uses `player-owned-memory-v2`: compact truth names `player_diameter_bracing_learned`, and public rows containing a `TechniqueLearned` event add `learner: Player`. The original domain event payload is unchanged; no old archive is rewritten. This is a synthetic research projection, not a new persistent campaign-memory service.

The preparation prompt names Player as the owner and explicitly leaves Sera's learning history unknown. Public histories still exclude inventories, supplies, seeds, model jobs and raw camera/room/player data.

## Offline reproduction

```sh
# Fresh output; builds pinned host tools, no credential reads/provider calls:
python3 tools/prepare_dialogue_evidence.py --output /tmp/rithmatics-owned-evidence
python3 tools/test_dialogue_evidence.py
cargo test -p game_core --test dialogue_evidence --locked
cargo test -p state_local --test dialogue_evidence --locked
cargo test -p ai_worker --test dialogue_evidence --example subq_eval --locked
```

Preparation emits **24 authored development proposals** over accepted synthetic states, plus four compact/public-history memory requests. Labels stay outside provider bodies. Cases cover rotated support/non-support and their negations, erased wards, all three source-binding layouts, locked versus unrestricted access, Player's real Study unlock and unknown Rival progression. The same typed context feeds generation, chat review and atomic questions. Savant transport overrides are preparation-only, as in the prior assessment; ordinary worker parameters are unchanged.

There is **no live mode or new allowance**. The old SubQ allowances remain consumed and untouched. Fresh data remains development data, not independent held-out evidence. Passing fixtures proves inputs/transport/replay, not that an LLM obeys them. A future separately bounded evaluation must inspect newly accepted prose, including unknown-versus-false assertions and role ownership, before any native/default promotion.

## Compatibility and verification

New context/source/focused-source fields are optional and omitted when absent. Historical v2–v12 generations, review-v1–v4, binding catalogues, default native prompts and accepted history decisions retain their old construction paths. No new engine/backend/provider I/O enters core. New executables can replay old histories; older executables cannot handle new prompt versions.

Headless tests cover actual rotated support, erasure/redrawing, guide-only binding wards, real breach/Study/rematch ownership, rejection/revision/approval, changed-context rejection, worker request/parse plumbing, checkpoint/full audit/reopen and duplicate result receipts. Hardware remains unrun; model quality and cross-platform bit identity are unproven. Exact offline preparation identities and final validation evidence are recorded with the PR.
