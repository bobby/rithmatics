# SubQ Snap and Savant assessment

Issue [#71](https://github.com/bobby/rithmatics/issues/71) assesses Snap as a typed decision provider and Savant as the rival's generative LLM. The owner authorized this bounded experiment using the existing key/credits. **Assessment complete; native defaults are unchanged.** Existing core rules, native scheduling, provider requests and accepted histories remain pinned.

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

The initial execution claims a fixed single-use allowance in ignored `build/evaluations/subq-assessment-v1-allowance/` before inference. Each request/body hash is synced before HTTP; implicit retries, ambient proxies and redirects are disabled. Exact official endpoints are fixed in code. The initial protocol stops on failed/uncertain transport; the reviewed remaining-work amendment below records unavailable cases without retrying them. Neither allowance can be reused. Never delete/reset this allowance to repeat an experiment. Invalid typed output is recorded as unavailable rather than semantic rejection; it cannot be applied as a valid model result.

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

The remaining-work phase ran from clean `9215517`. The [combined report](../fixtures/ai/subq-assessment-live-v1.json), SHA256 `789889a623e7423e647f54e26ffe48666f9c597468b73f1ee5621fd44d77ee7e`, includes the original8 attempts unchanged plus53 distinct new attempts: **61 total**, zero retries. Both allowances are consumed and must remain intact. It completed the entire declared scope without using the18 unused attempt slots.

| Measurement | Result |
| --- | --- |
| Snap frozen review labels |25/25 matches: all12 supported accepted, all13 unsupported withheld, no unavailable results. |
| Snap tactics |4/4 single choices accepted and replayed; plain selects ProbeWeakArc, braced-after-probe selects PressureBrace. Batch returns the same4 legal choices. |
| Savant frozen review labels |7/9 matches; braced and damaged each timed out at45 seconds. All7 returned judgments match; no semantic judgment is assigned to either timeout. |
| Actual Savant/Snap dialogue chains |9/9 approved on their first draft/review pair, checkpoint/full-audit/reopen match. Independent prose inspection finds8 with no specific error and1 unsupported accepted claim. |
| Memory |4/4 six-field answers match domain truth. Two8-encounter replies misattribute the player's learning to Sera; both reveal ambiguous ownership in the observation as well as a prose defect. |

### Semantic and character findings

The [source-grounded prose review](../fixtures/ai/subq-assessment-prose-review-v1.json) pins the raw report. In `guarded`, Savant says the brace “won't cover weak arc5.” Its actual input supplies the weak arc and brace count but no brace endpoints/orientation/support map. Actual fixture geometry cannot retrospectively ground that assertion. Snap approved it despite matching all25 frozen binary labels. **The generated-dialogue semantic gate remains failed.**

The8-encounter memory replies say “I've learned diameter bracing” as Sera, while domain progression belongs to Player. The compact `diameter_bracing_learned` field and public `TechniqueLearned` event omit an explicit owner, so this is also an observation/schema defect. Do not call4/4 structured field retrieval a memory-prose pass. Four dialogues teach diameter bracing, several largely restate the catalogue, won/conceded repeat their outcomes, and one memory reply ends with repeated arc5 text. Rich character continuity and novelty remain unproven.

### Latency, usage and long-history tradeoff

Successful direct HTTP calls have medians **0.293s for Snap** (range0.251–1.779s,39 returned) and **6.698s for Savant** (range1.749–38.906s,20 returned). Report the two45-second Savant timeouts separately; they are excluded from returned-call medians. These are mixed task sizes, no warmups and one batch sample, not controlled model/batching speed comparisons or worker/render-loop deadlines.

Observed usage is55,632 input/0 output tokens for Snap and135,034 input/14,117 completion tokens for Savant. Savant completion usage includes reasoning. The two timed-out Savant attempts have no returned usage; their consumption/billing is unknown. Aggregate batch usage is counted once. The conservative reservation guard totals$12.44761, **not an observed charge**. Published prices were Free; account balance/invoice were not queried, and no purchase/top-up occurred.

The compact memory requests each report148 prompt tokens. Public histories report41,434 and82,597 prompt tokens; all four field answers are correct, so longer context shows no measured field-accuracy gain here. The16-encounter history reports41,344 cached tokens; single-run timings do not isolate cache/context effects. This tests approximately83K reported prompt tokens at most, not4M-token capacity.

### Adoption decisions

- **Snap tactics:** retain as a candidate for bounded opt-in tactical trials. Legal variation and API/authority compatibility pass these fixtures; native sera-v5, interactive strategy quality and realtime/device participation remain unmeasured with this provider.
- **Snap semantic review:** defer production/default promotion. The perfect frozen score did not prevent a fresh unsupported approval.
- **Savant LLM role:** retain as a generative candidate, defer native/default rollout. Actual dialogue and structured memory work, but grounding/ownership and character-quality gates remain unresolved.
- **Savant semantic review:** defer; two unavailable cases fail its prospective gate. Use neither unavailable output nor strict JSON compliance as evidence of semantic correctness.

Next evidence needs explicit brace-support observations and player-owned progression fields, then newly authored/adjudicated cases and fresh encounters. Preserve existing templates as historical versions. Neither model may add accepted rewards/rules from prose. These development results do not establish generalization, production availability, physical tracking or first-playable completion. The ordinary worker's small output caps, non-unit temperatures and8/12-second timeouts are unchanged; pointing its current configuration at Savant is not yet a supported production setup.
