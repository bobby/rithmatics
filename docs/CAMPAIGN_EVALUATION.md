# Fresh campaign dialogue diagnostic

Issue [#89](https://github.com/bobby/rithmatics/issues/89) prepares a fresh quality diagnostic for **sera-v15 / sera-review-v7 / dialogue-evidence-v3**, used by [experimental native campaign dialogue](NATIVE_CAMPAIGN_DIALOGUE.md). No live run or new allowance is authorized by this document. Existing inference allowances remain consumed and untouched. Native defaults remain unchanged.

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

## Proposed execution — requires fresh owner approval

After explicit owner approval of this 32-call scope, with `SUBQ_API_KEY` already in the worker/host environment:

```sh
python3 tools/evaluate_campaign_dialogue.py --live \
  --prepared /tmp/rithmatics-campaign-prepared \
  --output /tmp/rithmatics-campaign-live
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

The offline/mock suite exercises all four revision chains, attempted-call dedup/caps, unavailable/terminal failures, plan/job integrity rejection, mutation during HTTP and no allowance recreation. It proves plumbing and bounded execution only. No hosted quality result is currently claimed.
