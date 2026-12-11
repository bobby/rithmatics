# Reviewed generated dialogue

The v6 corpus shows that valid source IDs do not establish prose correctness. New native requests use **sera-v8** generation and a separate **sera-review-v2** semantic classification job. Both consume **demo-lessons-v2**, which adds core-owned invariants about freehand geometry, scout interception, player/rival targeting and review versus study. Older templates/catalogues and recorded outcomes remain pinned.

## Durable workflow

1. A generation job proposes a `DialogueDraft` containing an exact observation, applicable lesson ID and fresh prose. The core validates its structure and current teaching context, records it as a proposal, and queues a review. It does not display the draft.
2. A separate model invocation classifies the immutable proposal as Supported, UnsupportedFact, UnsupportedRule, RoleConfusion, LessonMismatch or Unclear. The proposal is untrusted data in the review prompt. V2 requires an exact proposal quote and a short rule-based assessment before the verdict. Supported must quote the entire draft, while a rejection must quote an actual span. A typed Supported result is required before the core projects its prose and referenced rule into visible dialogue.
3. A rejected initial proposal queues one generation revision with the prior draft, verdict and assessment as explicit feedback. The revision receives its own review. A second rejection ends the chain with unavailable-lesson feedback; it never displays the rejected prose or repeats indefinitely.

Every stage is an ordinary authoritative job/result event, with provider/model/hash/token metadata. Review jobs reference the exact accepted generation job and proposal. Public queue commands cannot create arbitrary review jobs. Changed encounter, memory, teaching context or stale result prevents application. Snapshot/restart and full audit restore the pending stage without re-calling a provider for accepted results. Duplicate result commands cannot create extra follow-ups.

The semantic reviewer is a model, not a proof system. By default it uses the configured chat model through a separate request; `RITHMATICS_REVIEW_MODEL` can select another model at the same endpoint/key. Shared weights may produce correlated mistakes. Neither a Supported verdict nor successful replay establishes general truth. Validate against the frozen failures and inspect newly accepted prose.

## Budgets and real-time boundaries

Each job makes at most one provider request per attempt, reserved durably before provider I/O. The existing worker cap remains 24 reservations per spool and two attempts per job, with an eight-second HTTP timeout for existing/generation requests and a twelve-second timeout for evidence-bearing v2 reviews. A successful two-stage dialogue normally uses two calls; one revision can require four stages, with retries still bounded by the same spool cap.

The core reserves the entire remaining chain against its 16-job encounter cap. Initial generation reserves three follow-ups; its initial review reserves two; revision generation reserves one. Success or expiry releases unused reservations. Other model jobs cannot consume those slots, and tactical scheduling can fall back at the cap. At most one dialogue chain is active.

Ready tactical requests precede dialogue/review in each worker pass. Jobs interleave between generation and review; an in-flight HTTP call is not preempted. This is not a promise that model inference meets a combat deadline. No provider call enters the core, render loop or transaction.

## Evaluation

```sh
# Classify the frozen nine-case v6 corpus against its recorded agent labels.
python3 tools/evaluate_local_rival.py --review-corpus --output /tmp/rithmatics-review-corpus
# Generate, review, optionally revise, and checkpoint/replay nine game contexts.
python3 tools/evaluate_local_rival.py --reviewed-dialogue --output /tmp/rithmatics-reviewed-dialogue
```

Both modes require already downloaded local Ollama models and refuse cloud tags/proxies/downloads. `--review-model` selects a separately validated local model. The classifier benchmark is not a game replay. The end-to-end evaluation freezes discussion clocks, limits each case to eight worker passes (four stages with two attempts), and records every accepted draft/review request/result, final source, physical-call reservations and checkpoint/full-audit/restart evidence. It reports unavailable results explicitly; it does not turn rejection into a successful generated answer.

Runtime source/queue/budget checks and native synthetic smoke pass. Live classifier and end-to-end quality evidence is pending. The semantic milestone gate remains open until measured results support it; false accepts, false rejects, role ambiguity and latency must be reported separately.

## First reviewer experiments

The clean `cbc96bf` v1 frozen-corpus runs failed: [R7B](../fixtures/ai/command-r7b-review-v1.json) approved all nine proposals (4/9 label matches), while [Phi](../fixtures/ai/dolphin-phi-review-v1.json) rejected all nine (5/9). The [larger local model attempt](../fixtures/ai/muse-review-v1-load-failure.json) failed with HTTP 500 during warmup, before classifier evidence existed. These are retained failures, not successful semantic gates.

The new evidence-bearing v2 contract and v8 generation are separately pinned; v1/v7 behavior remains available for replay. Live v2 and end-to-end evidence is pending.

The [first v2 run](../fixtures/ai/command-r7b-review-v2-incomplete.json) rejected the novice case, then hit the old eight-second transport timeout on the learned case. It did not produce a complete classifier measurement. The harness now respects two existing attempts per case, records unavailable verdicts separately from rejection, and does not treat missing results as semantic decisions.

## Complete v2 measurement: semantic gate still failed

The clean `8191d49` [R7B run](../fixtures/ai/command-r7b-review-v2.json) produced nine contract-valid verdicts and matched 6/9 of the conservative supported/rejected labels. It rejected the novice and lesson-mismatch cases, but still approved the false scout/wave claim and both role/target ambiguities. It accepted all four cases with no specific error found. This is not a semantic pass. Some assessments also give weak or inaccurate rationales; the quote contract does not make the judgment correct.

The same-source [Phi run](../fixtures/ai/dolphin-phi-review-v2.json) produced one valid rejected verdict and eight unavailable results after bounded attempts; unavailable output is not counted as semantic rejection. No end-to-end live v8 conversation has yet been claimed successful. PR #32 remains draft while classifier input/quality is improved. The software workflow is verified independently of this failed model-quality criterion.

## Focused-evidence experiment

Opt-in `sera-v9` / `sera-review-v3` preserves the same four-stage budget and quoted assessment output, but retrieves only the selected lesson from the pinned catalogue. It retains all accepted facts and global invariants so off-topic claims are still checked. Typed role fields distinguish the human defensive weak arc, historical breach, and unavailable current rival weak arc. The worker emphasizes negative claims and requires the entire proposal to pass. Earlier request bodies and chains remain frozen; native Ask Sera still uses v8/v2.

Run `python3 tools/evaluate_local_rival.py --review-corpus --focused-review --output /tmp/rithmatics-focused-review` to measure this candidate. It is an offline classifier experiment, not yet evidence of improved quality or an accepted game conversation.
