# Reviewed generated dialogue

The v6 corpus shows that valid source IDs do not establish prose correctness. New native requests use **sera-v8** generation and a separate **sera-review-v2** semantic classification job. Both consume **demo-lessons-v2**, which adds core-owned invariants about freehand geometry, scout interception, player/rival targeting and review versus study. Older templates/catalogues and recorded outcomes remain pinned.

## Client outage recovery

The native laboratory bounds a pending dialogue → review → optional revision chain to a provisional 120 seconds of client monotonic time, measured from its first sync. Pausing combat does not reset this deadline. The next live poll after focus recovery or leaving historical review checks expiry before consuming a late result. Review/revision job changes retain the original deadline; accepted terminal output or expiry clears it. Reopening a journal starts a fresh client-session wait for any recovered chain; no persisted wall-clock timestamp or deterministic core deadline is implied.

While a dialogue/review job is pending, the existing Ask Sera control becomes Cancel Sera request. Cancellation/timeout records the existing authoritative AiExpired event, removes the pending job and publishes the normal cancellation tombstone. A late result cannot approve its hidden draft or affect a newer request. Neither path cancels tactical jobs, invokes a provider or resets encounter/worker budgets; retry can still be refused when those existing caps are exhausted. The fallback says dialogue is unavailable and leaves training playable. Poll transport/storage errors stop the laboratory until reopen instead of being ignored. This is outage recovery, not semantic validation or a deadline imposed on standalone worker/benchmark users.

## Durable workflow

1. A generation job proposes a `DialogueDraft` containing an exact observation, applicable lesson ID and fresh prose. The core validates its structure and current teaching context, records it as a proposal, and queues a review. It does not display the draft.
2. A separate model invocation classifies the immutable proposal as Supported, UnsupportedFact, UnsupportedRule, RoleConfusion, LessonMismatch or Unclear. The proposal is untrusted data in the review prompt. V2 requires an exact proposal quote and a short rule-based assessment before the verdict. Supported must quote the entire draft, while a rejection must quote an actual span. A typed Supported result is required before the core projects its prose and referenced rule into visible dialogue.
3. A rejected initial proposal queues one generation revision with the prior draft, verdict and assessment as explicit feedback. The revision receives its own review. A second rejection ends the chain with unavailable-lesson feedback; it never displays the rejected prose or repeats indefinitely.

Every stage is an ordinary authoritative job/result event, with provider/model/hash/token metadata. Review jobs reference the exact accepted generation job and proposal. Public queue commands cannot create arbitrary review jobs. Changed encounter, memory, teaching context or stale result prevents application. Snapshot/restart and full audit restore the pending stage without re-calling a provider for accepted results. Duplicate result commands cannot create extra follow-ups.

The semantic reviewer is a model, not a proof system. By default it uses the configured chat model through a separate request; `RITHMATICS_REVIEW_MODEL` can select another model at the same endpoint/key. Shared weights may produce correlated mistakes. Neither a Supported verdict nor successful replay establishes general truth. Validate against the frozen failures and inspect newly accepted prose.

The separate [four-boolean local diagnostic](LOCAL_BOOLEAN_REVIEW.md) removes quote/explanation output while retaining the frozen v4 source/proposal messages. Its clean Bonsai run still has three false accepts (6/9 matches), so shorter output does not resolve the recorded semantic gate. No production contract or defaults change.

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

Runtime source/queue/budget checks and native synthetic smoke pass. The classifier and end-to-end measurements below fail semantic quality. False accepts, false rejects, role ambiguity and latency are reported separately.

## First reviewer experiments

The clean `cbc96bf` v1 frozen-corpus runs failed: [R7B](../fixtures/ai/command-r7b-review-v1.json) approved all nine proposals (4/9 label matches), while [Phi](../fixtures/ai/dolphin-phi-review-v1.json) rejected all nine (5/9). The [larger local model attempt](../fixtures/ai/muse-review-v1-load-failure.json) failed with HTTP 500 during warmup, before classifier evidence existed. These are retained failures, not successful semantic gates.

The evidence-bearing v2 contract and v8 generation are separately pinned; v1/v7 behavior remains available for replay. V2 and end-to-end results are retained below.

The [first v2 run](../fixtures/ai/command-r7b-review-v2-incomplete.json) rejected the novice case, then hit the old eight-second transport timeout on the learned case. It did not produce a complete classifier measurement. The harness now respects two existing attempts per case, records unavailable verdicts separately from rejection, and does not treat missing results as semantic decisions.

## Complete v2 measurement: semantic gate still failed

The clean `8191d49` [R7B run](../fixtures/ai/command-r7b-review-v2.json) produced nine contract-valid verdicts and matched 6/9 of the conservative supported/rejected labels. It rejected the novice and lesson-mismatch cases, but still approved the false scout/wave claim and both role/target ambiguities. It accepted all four cases with no specific error found. This is not a semantic pass. Some assessments also give weak or inaccurate rationales; the quote contract does not make the judgment correct.

The same-source [Phi run](../fixtures/ai/dolphin-phi-review-v2.json) produced one valid rejected verdict and eight unavailable results after bounded attempts; unavailable output is not counted as semantic rejection. At this stage, no end-to-end live v8 conversation had been claimed successful; the later run below also failed semantic quality. The experimental software workflow is ready for code review independently of this failed model-quality criterion.

## Focused-evidence experiment

Opt-in `sera-v9` / `sera-review-v3` preserves the same four-stage budget and quoted assessment output, but retrieves only the selected lesson from the pinned catalogue. It retains all accepted facts and global invariants so off-topic claims are still checked. Typed role fields distinguish the human defensive weak arc, historical breach, and unavailable current rival weak arc. The worker emphasizes negative claims and requires the entire proposal to pass. Earlier request bodies and chains remain frozen; native Ask Sera still uses v8/v2.

Run `python3 tools/evaluate_local_rival.py --review-corpus --focused-review --output /tmp/rithmatics-focused-review` to measure this candidate. It is an offline classifier experiment, not yet evidence of improved quality or an accepted game conversation.

The clean `b71d8b3` [focused R7B benchmark](../fixtures/ai/command-r7b-review-v3.json) failed: eight unavailable outputs and only one contract-valid Supported result (won). An [additional novice diagnostic call](../fixtures/ai/command-r7b-review-v3-diagnostic.json), outside the benchmark budget/score, returned `claim: "Supported"` instead of quoting the proposal and approved the false snapping advice. The quote validation correctly rejects that response; relaxing it would not fix the semantic error. Native defaults remain unchanged.

A follow-up local load diagnostic explains the larger model's earlier HTTP 500: it requires 19.7 GiB, while this host has 18 GiB total and the server reported 12.8 GiB available. No local models were loaded at the time of inspection. This model is not currently a usable reviewer on this host; no downloads or paid inference were attempted.

## First full live v8 loop: semantic gate failed

The [nine-context run](../fixtures/ai/command-r7b-reviewed-v8.json) completed checkpoint/full-audit/restart checks with real generation and review. Eight dialogues were approved without revision; the learned case exhausted two invalid reviewer attempts and displayed unavailable feedback. All generated drafts remained hidden until approval. There were 19 physical-call reservations; whole-case latency was 6.84–10.91 seconds (median 8.57), including worker/authority/audit/checkpoints. Discussion clocks were frozen. The report explicitly records `source_dirty=true` at `b71d8b3`; it is not clean-source evidence.

[Manual inspection](../fixtures/ai/command-r7b-reviewed-v8-review.json), pinned to the raw artifact hash, found two accepted role/target errors: plain tells the player to strike their own weak arc while aiming at the rival; won calls the human defensive weak arc 5 the location of their attacks even though the recorded winning breach was arc 36. The other six accepted samples had no specific error found, but guarded/damaged lessons repeat identical rule wording and do not establish rich character variation. No actual live revision was exercised in this run. Persistence/approval-only display pass; semantic/character quality remains failed. The durable workflow is ready for review as experimental infrastructure; production model promotion and milestone completion remain unproven.

## Other installed local runtimes

The corpus harness accepts `--local-model-path` (an existing MLX directory or GGUF file), `--server-url http://127.0.0.1:8087`, and `--model` matching the local server's advertised ID. This mode currently requires `--review-corpus`. It hashes model/config/tokenizer/template files, checks the advertised ID, and records identity evidence; it does not attest server internals. It never downloads weights or starts a server. Use a locally controlled server with downloads/remote-code loading disabled. The existing Ollama path retains its tag/digest/remote-proxy checks.

The clean `ebead8d` [installed Bonsai 8B / MLX run](../fixtures/ai/bonsai8-mlx-schema-review-v2.json) produced nine unavailable cases. The installed MLX server does not implement the requested `response_format` constrained decoding; an [extra novice diagnostic](../fixtures/ai/bonsai8-mlx-schema-diagnostic.json) correctly identified the false snapping claim but returned Markdown instead of the required JSON. This is not a nine-case semantic score or evidence of general reviewer quality.

For such servers, explicitly select `RITHMATICS_LLM_JSON_MODE=prompt` in the worker, or `--json-prompt` in a local-file corpus benchmark. This replaces the unsupported transport schema with a system instruction containing the identical JSON schema; output parsing, quoted-claim checks and core acceptance remain strict. There is no Markdown extraction, output repair or automatic fallback. Schema mode remains the default, and recorded base requests are unchanged. Reports record the transport and exact submitted body. Prompt mode offers best-effort generation, not constrained decoding.

The clean `3e4d009` [Bonsai 8B prompt-mode run](../fixtures/ai/bonsai8-mlx-prompt-review-v2.json) produced two valid verdicts (learned rejected, conceded supported) and seven unavailable cases, after the same bounded attempts. This fails the corpus gate; unavailable does not mean semantic rejection. The [additional novice diagnostic](../fixtures/ai/bonsai8-mlx-prompt-diagnostic.json) returned JSON but exceeded the 160-character assessment bound and gave a weak Unclear rationale instead of identifying the snapping contradiction. The earlier correct Markdown diagnostic is one promising observation, not a reason to promote this model.

The owner suggested [Bonsai 2.5 27B](https://prismml.com/news/bonsai-2-5-27b). The existing July-era local 27B is a different release; the installed llama.cpp build b6300 rejected its tensor type. The current release needs a [compatible runtime](https://docs.prismml.com/download/formats). The initial isolated download proposal (~6 GB) was rejected by automatic approval review pending explicit owner authorization. The owner subsequently approved it. The weights and compatible runtime are now downloaded into `/tmp/rithmatics-bonsai25` and verified against their published SHA256 hashes; existing model files and global runtimes were preserved.

The [Bonsai2.5 provenance](../fixtures/ai/bonsai25-runtime.json) pins the model revision, weight/archive/binary hashes and serving parameters. Initial classification uses the unchanged review-v2 corpus with constrained JSON, 4,096 context tokens, one slot, and reasoning disabled. This is a server/model experiment; no game default or acceptance rule has changed.

The clean `7fbb876` [Bonsai2.5 review-v2 run](../fixtures/ai/bonsai25-review-v2.json) produced nine valid verdicts after bounded retries, matching 7/9 binary corpus labels. It catches snapping and both role/target ambiguities, but still approves the clear false scout/wave claim and falsely rejects the braced case. Some rationales are weak or inaccurate; e.g. the damaged rejection complains about the word “opponent” rather than identifying the actual owner/target ambiguity. Transport retries also occurred. This is an improvement on one small frozen corpus, not a semantic pass or a model promotion. The focused review-v3 candidate will be measured separately against the same cases.

The clean `11be527` [Bonsai2.5 focused-v3 run](../fixtures/ai/bonsai25-review-v3.json) also matched 7/9 labels, with one unavailable case. It fixed v2's braced false rejection, but falsely rejected won and did not produce a contract-valid plain result. The [extra plain diagnostic](../fixtures/ai/bonsai25-review-v3-diagnostic.json) correctly returned UnsupportedRule for the scout/wave claim, but its assessment ended in a newline; strict metadata validation rejected it. This diagnostic is outside the corpus budget/score. Context relevance, semantic judgment and output-format compliance are distinct problems; a more focused prompt improves some decisions without establishing a reliable verifier. Native defaults remain unchanged.

Next research direction: test narrow, typed judgments (role ownership, rule contradiction, selected-lesson alignment) independently, using a Jev-style classifier where measured latency/accuracy supports it. Keep physical combat prediction in its separate benchmark. A generated prose explanation should not be necessary to select a combat action. No Jev service calls or model promotion are claimed here.


## Explicit speech perspective experiment

Opt-in generation `sera-v10` and review `sera-review-v4` add a core-owned speech perspective: Sera/Rival is the speaker, Player is the addressee, first-person pronouns refer to Rival and second-person pronouns to Player. Generation receives that mapping; chat review also distinguishes instructions/hypothetical practice from assertions of completed history. Atomic review includes the same mapping in trusted sources, with its unchanged experimental policy. Historical generation/review bodies and native v8/review-v2 defaults remain pinned.

The [16 authored paired diagnostics](../fixtures/ai/dialogue-perspective-cases-v1.json) vary human/rival targets, past/current targets, repair ownership, negative ability claims and review versus Study. Their labels follow demo adaptations, not book canon. They are explicit development examples, not independent held-out data or evidence of generalization. Each proposal is structurally valid so metadata rejection cannot masquerade as semantic detection.

Use the existing downloaded local runtime/model, then run:

```sh
python3 tools/evaluate_local_rival.py --review-corpus --perspective-review --perspective-corpus \
  --local-model-path /tmp/rithmatics-bonsai25/Ternary-Bonsai-2.5-27B-PTQ1_0.gguf \
  --model rithmatics-bonsai25-27b --output /tmp/rithmatics-perspective-paired
```

Omit `--perspective-corpus` to retain the original nine-case regression set. Local inference does not use Jev credentials or paid calls. The clean `e03e5ff` [original nine-case local run](../fixtures/ai/bonsai25-review-v4.json) matched6/9 binary labels with zero unavailable cases. It still approved the false scout/wave claim and falsely rejected won and conceded; the damaged abstention cites an output-copy requirement rather than the actual ownership ambiguity. Some assessments are weak or cut off even when structurally valid. The measured result does not improve on the earlier7/9 v2/v3 runs. The same clean-source [paired run](../fixtures/ai/bonsai25-perspective-paired-v1.json) matched14/16 binary labels: all8 false examples received explicit rejections,6 supported examples were approved and2 supported examples abstained. It had zero unavailable cases but27 reserved worker attempts plus one warmup. The original nine-case run used13 reserved worker attempts plus one warmup. These are local calls; the successful proposals remain capped at240 characters and review assessments at160, and some explanations end mid-sentence. The paired examples are authored diagnostics, not held-out evidence; the original false accept prevents promotion. No further paid Jev calls, native default changes or model promotion occurred; the semantic blocker on #32 remains open.
