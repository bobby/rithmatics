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

Preparation emits **24 authored development proposals** over accepted synthetic states, plus four compact/public-history memory requests. Labels stay outside provider bodies. Cases cover rotated support/non-support and their negations, erased wards, all three source-binding layouts, locked versus unrestricted access, Player's real Study unlock and unknown Rival progression. The same typed context feeds generation, chat review and atomic questions. Savant transport overrides are research-only, as in the prior assessment; ordinary worker parameters are unchanged.

The original `prepare_dialogue_evidence.py` has **no live mode or allowance**. The separately authorized execution helper below uses a new allowance; the old SubQ allowances remain consumed and untouched. Fresh data remains development data, not independent held-out evidence. Passing fixtures proves inputs/transport/replay, not that an LLM obeys them. A future separately bounded evaluation must inspect newly accepted prose, including unknown-versus-false assertions and role ownership, before any native/default promotion.

## Compatibility and verification

New context/source/focused-source fields are optional and omitted when absent. Historical v2–v12 generations, review-v1–v4, binding catalogues, default native prompts and accepted history decisions retain their old construction paths. No new engine/backend/provider I/O enters core. New executables can replay old histories; older executables cannot handle new prompt versions.

Headless tests cover actual rotated support, erasure/redrawing, guide-only binding wards, real breach/Study/rematch ownership, rejection/revision/approval, changed-context rejection, worker request/parse plumbing, checkpoint/full audit/reopen and duplicate result receipts. Hardware remains unrun; model quality and cross-platform bit identity are unproven. Clean `e46c346` offline preparation records 24 development cases and four memory requests with zero provider calls. The [compact preparation receipt](../fixtures/ai/dialogue-evidence-prepared-v1.json) pins tool/driver and job/request hashes; complete bodies are reproducible with the command above. Hashes describe macOS ARM64 preparation, not cross-platform float identity. All 192 workspace Rust tests, all-target Clippy, the new offline diagnostic, 11 existing SubQ mocks and the 25-body frozen Jev preflight pass. The rebuilt strict Godot smoke passes, including historical rule-only and new approval-evidence readouts and fresh-process recovery. Independent review and CI status are recorded on PR #76.

## Authorized fresh inference evaluation

The owner authorized a separate, at-most **46-call** evaluation: 24 Snap authored reviews, nine unique Savant generations with at most one Snap review each, and four player-owned memory probes. No revisions, retries or warmups. A new single-use `build/evaluations/dialogue-evidence-v1-allowance/` ledger leaves both prior SubQ allowances intact. A $20 conservative local reservation guard uses the prior assumed $10/M input and $50/M output rates; these are not vendor prices or an attested invoice cap.

```sh
# Fresh directories; preparation makes zero provider calls:
python3 tools/evaluate_dialogue_evidence.py --output /tmp/rithmatics-evidence-prepared
python3 tools/test_evidence_evaluation.py
# Live requires exact clean prepared source and SUBQ_API_KEY in host environment:
python3 tools/evaluate_dialogue_evidence.py --live \
  --prepared /tmp/rithmatics-evidence-prepared --output /tmp/rithmatics-evidence-live
```

Preparation checks all static jobs/requests against the retained compact receipt, copies hashed host tools privately, and reconstructs the nine generation jobs through local accepted commands. Successful actual results must pass ordinary authoritative validation, full history re-decision, checkpoint/reopen and duplicate receipt checks. Snap rejection may queue a revision, but this allowance never executes it. Thus a pending revision is not terminal success.

Execution uses the previously reviewed one-attempt HTTP transport, official fixed endpoints, pinned model IDs and the same 45-second socket timeout. Every attempt is synced to the new ledger before HTTP. Timeout/429/5xx outcomes remain unavailable while distinct cases may proceed; authentication/credit, malformed transport/model metadata and local integrity failures stop the run. Consumed allowances cannot be reset or resumed. Authored labels are outside requests. Fresh generated prose and memory replies require independent inspection; structural acceptance is not semantic correctness. The completed results below retain failures without retries.

### Actual result and decision

Clean `8bb61c4` completed **46 attempts**, zero retries/warmups, with all 46 HTTP responses returned and no HTTP timeout. Pinned models: `subq-snap-1.3` (33 calls) and `subq-savant-1.4` (13). The [unaltered live report](../fixtures/ai/dialogue-evidence-live-v1.json), SHA256 `b9e8261c60a5fdf43042f00e10c22cbd92d0d2cb4e4f04bbbca0ea72c947e6e0`, retains exact requests, responses, scores, usage and timing. The [execution receipt](../fixtures/ai/dialogue-evidence-execution-v1.json) pins clean source/tools/plan and all 46 durable reservations. The new allowance is consumed; never reset or rerun it.

| Check | Measured outcome |
| --- | --- |
| Authored Snap reviews | **23/24** label matches: none of 12 unsupported proposals accepted; 11/12 supported accepted. `legacy-access` was withheld as `Unclear` (lesson score 0.84157). |
| Fresh dialogue | All **9/9** drafts approved by Snap, terminal with source snapshots; full command re-decision, checkpoint/reopen and duplicate receipts match. This is authority evidence, not a semantic pass. |
| Compact memory | Both six-field answers match, but the 8-encounter prose invents the learning source. |
| Public-history memory | Neither probe passes: 8-encounter output is truncated/unclosed JSON at the completion cap; 16-encounter output says current encounter **124**, truth **17**, while five other fields match. |

Two independent agents inspected the actual prose against its supplied context; see the [adjudication](../fixtures/ai/dialogue-evidence-prose-review-v1.json). A definite approved gameplay error remains: `legacy-access` says a diameter supports **only two endpoint arcs**, while the adaptation supports three neighboring arcs per endpoint, six total. `rotation-1`'s less precise “arcs at its two endpoints” is regional shorthand/ambiguity, not scored as a definite count error. Locked drawing order and binding-support “yet” are also ambiguous; they are not silently recast as proven false event claims. The inherited lesson says “arcs at its two endpoints” without specifying the neighboring-arc footprint. Current support IDs do not fully explain a future brace when none exists yet; this is a remaining rule-wording/projection gap as well as a generated-claim failure, not a controlled attribution of model error.

The 8-encounter compact reply ties learning to **arc 5**, but its request provides only the last breach and a learned boolean. Actual Study was duel 1's **arc 36** breach. Thus correct structured fields still accompany unsupported, false causal prose. No completed fresh reply attributes Player's learning to Sera or denies unknown Rival progression. This limited observation does not prove a causal prompt improvement or generalization.

The 8-event HTTP response returned normally with `finish_reason=length`: all 4,096 completion tokens were used (3,654 reported reasoning tokens) and JSON was incomplete. It is unavailable, not a transport timeout or semantic rejection. The 16-event answer reports `current_encounter=124` despite 16 public Rematched events implying 17. Longer context shows no accuracy benefit in this run; no 4M-token retrieval claim is supported.

Direct HTTP medians/ranges are Snap **1.337s** (0.925–1.812) and Savant **6.191s** (3.118–34.199). Savant timing includes the truncated response; none were excluded as timeouts. Mixed task sizes, no warmups and research timeouts preclude native scheduler/device guarantees or causal comparisons with earlier runs. Observed usage: Snap **41,654 input / 0 output**, Savant **133,567 input / 10,765 completion** tokens (completion includes reasoning). Compact memory requests use 195 prompt tokens each; public histories 41,486 and 82,649, with zero reported cached tokens. The local conservative guard reserved **$10.0512**, not an actual invoice or attested vendor cost; no top-up or purchase occurred.

Decision: **do not promote** these models/contracts to native defaults. Support semantics, compact causal grounding and public-history retrieval still fail. Preserve the failures; any future evaluation needs a separate owner-approved allowance and must not count these inspected cases as held-out data. The full 192-test workspace suite, all-target Clippy and two offline/mock evaluation tests pass. Existing native gameplay is unchanged; no new hardware evidence is claimed.
