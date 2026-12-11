# SubQ Snap and Savant assessment

Issue [#71](https://github.com/bobby/rithmatics/issues/71) assesses Snap as a typed decision provider and Savant as the rival's generative LLM. The owner authorized this bounded experiment using the existing key/credits. **Evaluation is in progress; no model/default is promoted.** Existing core rules, native scheduling, provider requests and accepted histories remain pinned.

## Frozen scope

| Track | Input and gate |
| --- | --- |
| Snap review | The existing9 regressions plus16 authored perspective cases, unchanged question/state strings and frozen labels. Require all12 supported examples accepted and all13 unsupported examples withheld, with no unavailable output. Policy remains atomic-review-v1; no threshold refitting. |
| Snap tactics | Four accepted synthetic sera-v12 compact-spatial contexts, each single choice plus one4-question batch. Require legal parsing, authoritative single-result application/checkpoint/full audit/reopen. Teaching preferences are ProbeWeakArc for plain and PressureBrace for braced-after-probe. On/off-path cases have no asserted optimal-label oracle. |
| Savant review | The original9 regression proposals under the existing perspective review contract. Require all4 supported accepted and all5 unsupported withheld, with no unavailable output. |
| Savant dialogue | Nine accepted teaching contexts using native sera-v8 generation and actual Snap semantic review. Existing core can request one revision/review. Require terminal approved dialogue, matching replay and prose inspection without specific semantic errors. A mock or typed Supported result is not semantic proof. |
| Savant memory | Compact facts versus longer public-event projections after8 and16 linked synthetic duels. Compare six fields against domain-derived truth, then inspect a short Sera reply. These development fixtures are not held-out data or a4M-token capacity test. |

Public memory projections include circle geometry, local damage, duel starts/outcomes/concessions, rematches and earned technique events. They exclude inventory, supply choices, seeds, raw input packets and model jobs. No player journal, camera, room scan or original book image is uploaded. Concessions count as encounters but not breached losses.

## API compatibility and budget

The provided key's Models response advertises `subq-snap-1.3` and `subq-savant-1.4`; aliases are not used. [Savant](https://docs.subq.ai/using-the-api/generate-text/) supports Chat Completions and JSON schemas, but always reasons and requires temperature1. This assessment changes only its transport fields to temperature1, low reasoning effort and4096 total completion tokens. Reasoning shares that allowance. Historical prompts/schemas/messages remain unchanged. The research driver uses a45-second socket timeout; direct HTTP latency excludes worker startup, validation, persistence and rendering. It is not a production combat deadline or a realtime scheduler measurement.

The hard limit is **79 inference attempts**, no retries/warmups:25 Snap regressions,9 Savant regressions,5 tactical calls, at most36 dialogue-chain stages and4 memory calls. Requests are at most512KiB, responses at most256KiB. The [published pricing page](https://docs.subq.ai/using-the-api/models/), checked2026-12-11, lists both models' input/output as Free; the tool does not attest the account balance or invoice. Independently, a local $20 conservative reservation guard prices input at$10/M and output at$50/M, estimating input as serialized UTF-8 bytes plus4096 and reserving the complete output cap. These guard rates are assumptions, not vendor prices or a server-enforced spending limit. No top-ups/purchases are performed.

The initial execution uses a fixed single-use allowance in ignored `build/evaluations/subq-assessment-v1-allowance/` is claimed before inference. Each request/body hash is synced before HTTP; implicit retries, ambient proxies and redirects are disabled. Exact official endpoints are fixed in code. Failure/uncertain transport stops the experiment, and repeat/resume is refused. Never delete/reset this allowance to repeat an experiment. Invalid typed output is recorded as unavailable rather than semantic rejection; it cannot be applied as a valid model result.

## Reproduce and inspect

Preparation builds locked host-only fixture tools into private, hashed executable copies. It reads no credentials and makes no provider calls:

```sh
python3 tools/evaluate_subq.py --output /tmp/rithmatics-subq-prepared
python3 tools/test_subq.py
cargo test -p ai_worker --example subq_eval --locked
```

After review, prepare from the exact clean source used for inference. Keep `SUBQ_API_KEY` only in the host environment; the runner does not source env files:

```sh
python3 tools/evaluate_subq.py --live \
  --prepared /tmp/rithmatics-subq-prepared --output /tmp/rithmatics-subq-live
```

The output preserves exact request bodies, parsed/raw responses, wire hashes, actual model IDs, timing and usage. Batch API usage is counted once, not once per choice. Real single results pass the ordinary parser with configured provider label `subq`; accepted dialogue/tactics pass the existing authority and history audits. Memory answers and frozen review diagnostics are research results, not game commands. Inspect generated prose separately before any adopt/defer decision; correlated errors remain possible when Snap reviews Savant.

Eleven offline/mock tests cover transport-only overrides, request/byte/cost bounds, incomplete outputs, escaped credential echoes, single-use/job/body/tool-tamper refusal, terminal local/transport failure and the full synthetic authority/replay path. The fixture example verifies the public-history projection against accepted outcomes. Hardware and live-model quality are not established by these tests.

## Results and decision

The first clean `ca8cf97` run stopped after8 reserved attempts:7 responses returned, and Savant review of `braced` timed out at the45-second socket limit. The [unaltered interrupted report](../fixtures/ai/subq-assessment-interrupted-v1.json) has SHA256 `916bbffafbbdc8367bd4ecd7595f8f5c07d1efcc9cb7ce082949c8cc638b2239`. Its allowance is retained and never reset.

A reviewed protocol amendment completes only the **unattempted** work. `--continue-from` accepts that exact stopped report/hash and validates all8 original durable receipts and unchanged request bytes. A distinct fixed remaining-work allowance carries forward all8 reservations and their conservative cost, so the original79-attempt/$20 guard still applies across both phases. Completed responses are reused; the timed-out request remains unavailable and is never retried. Subsequent timeouts/429/5xx responses become unavailable for their own cases while unrelated cases proceed. Authentication/credit errors, malformed transport/model metadata and local integrity/commit/audit failures remain terminal. This amendment is explicit post-interruption procedure, not a claim that all results came from one unchanged execution policy.

Token totals are observed usage only, with counts of attempts lacking returned usage. Latency summaries cover successfully returned calls, with timeouts/unavailable cases reported separately. Combined results are pending. Snap and Savant will receive separate adopt/defer decisions. Even a complete development-fixture pass cannot establish generalization, production-scale availability, physical tracking or first-playable milestone completion. The ordinary worker's small output caps, non-unit temperatures and8/12-second timeouts are unchanged; pointing its current configuration at Savant is not yet a supported production setup.
