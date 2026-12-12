# Fresh campaign dialogue diagnostic

Issue [#89](https://github.com/bobby/rithmatics/issues/89) prepares a fresh quality diagnostic for **sera-v15 / sera-review-v7 / dialogue-evidence-v3**, used by [experimental native campaign dialogue](NATIVE_CAMPAIGN_DIALOGUE.md). The owner-approved run completed with 26 requests on clean merged main `ac5121f`; its results are below. This document authorizes no further calls. All earlier allowances remain untouched, and the new allowance is closed. Native defaults remain unchanged.

## Prepared scope

Four persistent synthetic histories contain **0, 3, 8 and 16 completed encounters**, then queue the real `QueueCampaignDialogue` command with the authority's accepted memory. A helper re-decides original request prefixes from the existing sixteen-encounter fixture and checks the resulting events against the source bytes. It adds a new circle and two overlapping training diameters to nonzero prefixes, checking six saturated supported arcs. These are declared gameplay adaptations, not canonical formulas.

The zero-encounter apprentice is locked. Later histories learned bracing through Study of duel 1's arc 36 breach. The three-encounter prefix ends with concession while retaining duel 2's arc 5 breach; the eight-encounter prefix also distinguishes its latest arc 5 breach from the original learning source. The sixteen-encounter case tests longer-history compact input without sending the complete event log.

Eight paired authored cases (16 Snap requests) cover Player/Rival ownership, original Study source versus latest breach, encounter counters, concessions, unknown versus false Rival knowledge, six eligible support arcs, saturation and retained breach history. Labels are retained outside provider bodies. These are inspected development cases, not held-out generalization evidence.

Four fresh generation chains use the pinned Savant/Snap pair. Each permits generation→review and, only after rejection, at most one revision→review. A failed/unsupported second draft cannot loop. Successful results are applied by ordinary authoritative commands, audited, checkpointed, reopened and deduplicated. The memory at request remains pinned through revision and final displayed-source evidence.

Maximum: **32 physical requests** (16 authored reviews plus at most 16 chain requests), with no retries or warmups. All-first-pass approval would use 24; unused slots close with the run. Timeouts/429/5xx are unavailable, not retried. Authentication/credit, transport metadata or local integrity failures stop execution. Rejected/unavailable replies remain evidence; a completed assessment is not a semantic pass.

## Offline preparation

```sh
python3 tools/evaluate_campaign_dialogue.py --output /tmp/rithmatics-campaign-prepared
python3 tools/test_campaign_evaluation.py
```

Preparation is offline, reads no credentials, makes no provider calls and creates no allowance. It writes `plan.json`/`plan.sha256`, exact authored/jobs/request bodies, accepted synthetic histories and private hashed host executables. Use a fresh output directory. The plan records source/driver/transport identities and current source cleanliness. Re-prepare from the exact clean source intended for execution; a dirty or changed source is refused before live calls. Tests use mocked HTTP only.

## Completed execution — allowance closed

The owner explicitly approved this 32-request scope. The completed run used the following commands with `SUBQ_API_KEY` in the host environment. These are an execution record, not instructions to rerun the spent allowance:

```sh
python3 tools/evaluate_campaign_dialogue.py --live \
  --prepared build/evaluations/campaign-v1-prepared-main-ac5121f \
  --output build/evaluations/campaign-v1-live-main-ac5121f
```

The new single-use allowance is `build/evaluations/campaign-dialogue-v1-allowance/`. Never delete/reset/reuse it or resume a stopped run. Each attempt is durably reserved before HTTP. The exact clean source, hashed tools, input histories/jobs and request bodies are checked. Each job is rechecked around formatting, HTTP and parsing; initial histories are checked again before their chain starts, and history changes during a request stop the run. Prior SubQ/Jev allowances are neither continued nor reset.

Transport reuses the reviewed pinned endpoints/models and one-attempt parser from `evaluate_subq.py`. Requests use Savant 1.4 (temperature 1, low reasoning, 4096-token cap) and Snap 1.3. A 45-second socket timeout is shared across diagnostic requests. This is a direct HTTP benchmark with a frozen game clock, **not** a native worker run or proof of its 12-second review timeout, 120-second chain wait, realtime tactical deadline or XR behavior. The conservative local reservation guard remains $20 using assumed $10/M input and $50/M output; these are not vendor prices or an invoice cap. Request/response/token/latency artifacts contain synthetic game data and no credential values.

## Review and decision

Before any model/default promotion:

- Compare all 16 authored verdicts with their labels: supported coverage, unsupported rejection and unavailable counts remain separate. Require all eight supported cases accepted and all eight unsupported cases withheld for this diagnostic; report every failure instead of relaxing thresholds after inspection.
- Independently inspect every generated and revised text, including withheld drafts. No unsupported rules, role reversals, invented learning/causality, erased historical breaches or confusion between event sequence and encounter number. Inspect the actual displayed text, not only typed field membership or a Supported verdict.
- Record whether fresh generations meaningfully reference accepted memory. Generic drawing advice does not establish remembered relationships or long-term adaptation. Model-generated text cannot change authoritative counters, rewards, rules or progression.
- Verify accepted source snapshots, full re-decision, checkpoint/reopen and duplicate receipts. Report rejection/unavailable/unfinished chains without counting them as successes.
- Keep actual live desktop rematches, provider-outage behavior and hardware measurements as separate gates. Passing authored diagnostics alone cannot close #15 or establish general semantic reliability.

The offline/mock suite exercises all four revision chains, attempted-call dedup/caps, unavailable/terminal failures, plan/job integrity rejection, mutation during HTTP and no allowance recreation. It proves plumbing and bounded execution only. The hosted development results below remain distinct from general semantic reliability or native playtest evidence.

## Actual result and decision

The [unaltered live report](../fixtures/ai/campaign-dialogue-live-v1.json), SHA256 `f488d1dc6d45d7743f3d2f2f62186cd97166b42c76076923a6046b333a5d09ba`, retains 26 requests/responses from clean `ac5121f394b0099c5b255b4f0955c314423f30b3`. The [execution receipt](../fixtures/ai/campaign-dialogue-execution-v1.json) pins source, plan, tools, all 26 durable reservations and verified response-wire hashes. There were **zero retries, warmups or unavailable responses**. Six unused slots are closed; never reset/resume the allowance.

| Measure | Actual result |
| --- | --- |
| Authored supported coverage | 8/8 accepted |
| Authored unsupported rejection | 8/8 withheld; no unavailable judgments |
| Fresh chains | 3/4 approved (3/8/16 completed encounters); novice 0 withheld after generation and its one revision |
| Authority/history checks | All 10 completed stages match full re-decision, checkpoint/reopen and duplicate receipts; all four chains finish with no pending jobs |
| Snap 1.3 | 21 requests; direct HTTP median 0.562 s, min 0.306 s, max 1.403 s; 42,942 reported input tokens |
| Savant 1.4 | 5 requests; direct HTTP median 6.863 s, min 3.606 s, max 15.213 s; 8,340 prompt and 2,549 completion tokens |
| Local reservation guard | $4.34578 reserved under the conservative assumptions; **not an invoice/actual-charge figure** |

The authored diagnostic passes its predeclared 16-label criterion. The [separate prose review](../fixtures/ai/campaign-dialogue-prose-review-v1.json) covers all five generated/revised drafts, including the two withheld novice replies. Primary and independent inspection found no definite unsupported rule or role reversal, while qualifying the temporal ambiguity below. Independent read-only full audits also reproduce all four terminal histories without changing any chain-file bytes (batches/events: 6/10, 40/112, 100/281, 177/504).

The novice drafts instruct the Player to draw a freehand circle before beginning. Both are withheld as Unclear because role probabilities 0.859752 and 0.889509 fall below the unchanged 0.9 approval threshold. Other dimensions exceed 0.97. The wording When play resumes appears in both novice drafts and the three-encounter reply without a supplied paused-state fact; the source starts unpaused. This is a temporal/pause-presupposition ambiguity. Withholding may be over-conservative, but these are not unqualified semantic false negatives. Keep the coverage limitation and do not retrospectively relax the policy to claim four successful chains.

The eight-encounter reply correctly describes three eligible arcs per diameter endpoint, overlap/saturation and Player-owned learned bracing. The three- and sixteen-encounter replies give generic preparation/start advice. No generated reply recalls the specific Study encounter/arc, concession chronology or learned relationship. Acknowledging learned bracing does not establish that the new historical summary, rather than existing progression facts, caused the wording. Longer compact input is parsed and replayed correctly, but meaningful long-term relationship/causal recall remains unproven.

**Decision: preserve experimental/native defaults.** This is encouraging development evidence for the explicit support/memory contract, not a held-out quality result or a native realtime demonstration. Temporal ambiguity remains even among approved prose. No threshold, model, prompt or gameplay rule was changed after observing the results. Live desktop rematches, native provider deadlines/outages, broader adaptive behavior and all physical Quest/Aura measurements remain separate gates under #15.
