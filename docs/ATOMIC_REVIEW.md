# Atomic semantic review experiment

This opt-in experiment contributes to issues #11 and #12. It tests a Jev-style alternative to generating a prose verdict/explanation. No live Jev quality or latency is claimed, and the native game default is unchanged.

TypeSafe's [Noul](https://docs.typesafe.ai/primitives/noul) returns a yes probability; independent questions can be batched through the [System One API](https://docs.typesafe.ai/api/system-one). We ask four questions against the same immutable proposal and focused core-owned sources:

- Are asserted state/history facts supported?
- Are all mechanical claims, including negative ones, consistent with the rules?
- Are human/rival ownership and current/past targets clear?
- Does the prose teach the selected lesson, allowing paraphrase?

Each question contains its full meaning: question IDs are for code, and are not relied on as instructions. Known rules stay in core-owned context. A lesson omitting an ability does not prohibit it. Generated proposal text is data, not instructions.

## Composition and recording

`atomic-review-v1` is an experimental, uncalibrated policy: approve only if all four probabilities are at least 0.9. If any is at most 0.1, classify the lowest probability as its corresponding violation. Other cases abstain as Unclear. These thresholds need target-domain evaluation; they are not universal certainty guarantees.

The worker makes one batched HTTP call per attempt. It validates complete Noul answers and finite probabilities in [0,1], records all four full-precision values and the policy ID in optional ModelResult metadata, and constructs a short deterministic diagnostic assessment. This assessment is metadata for the existing revision loop; player dialogue remains generated prose. The claim field references the entire proposal, not a model-selected failing span.

The pure core recomputes the verdict and diagnostic from the recorded probabilities and rejects inconsistencies. JSON parsing enables exact float round-tripping; a durable regression covers a probability whose diagnostic previously changed after reopen. It cannot establish whether the model's probabilities are semantically correct. Existing source, stale-context, job identity, reservation, duplicate and single-revision checks still apply. No assessment newline or quotation-generation task is needed from Jev. Earlier result JSON omits the new optional field and replays unchanged. Old chat request bodies and default dispatch stay pinned.

## Prepare without network calls

```sh
python3 tools/evaluate_atomic_review.py --output /tmp/rithmatics-atomic-review
```

Default mode only builds local tools and prepares the same nine frozen v6 proposals, their exact batched requests and provenance manifest. It does not read API credentials or send requests. `--model` selects the requested API model identifier; a live response records the actual returned version. The label set includes conservative ambiguities and is not a formal truth oracle. Additional held-out dialogue is required before promotion.

After owner approval for paid inference, `--live` validates exactly nine unique labeled cases and reserves each worker pass before launch. It can execute at most two attempts per case, eighteen worker passes/physical-call reservations total. The nineteenth pass is rejected before any paid work. It requires `TYPESAFE_API_KEY` in the worker environment, never in chat or source control. `TYPESAFE_ENDPOINT` may override the HTTPS endpoint or use a local mock. The worker's existing twelve-second review timeout, size limit and retry/call bounds remain active. Reports preserve exact requests, typed outputs, probabilities, token usage, elapsed worker time, unavailable cases and binary label matches. No missing result is counted as semantic rejection. Eighteen requests contain four questions each; question count affects provider token cost. No hosted-price estimate is asserted.

## Configure an approved worker

Set `RITHMATICS_REVIEW_PROVIDER=typesafe` and configure existing `TYPESAFE_MODEL`, `TYPESAFE_API_KEY`, optionally `TYPESAFE_ENDPOINT`. Generation continues using the separate `RITHMATICS_LLM_*` endpoint; `RITHMATICS_REVIEW_MODEL` remains a chat-review-only override. Provider credentials stay outside core and Godot. Typesafe review supports the evidence-bearing v2/v3 contracts; legacy review-v1 stays chat-only and is rejected before HTTP in atomic mode.

Do not enable this provider by default or call it reliable based on typed output alone. The next gate is false accepts/rejects and abstention on the retained corpus plus held-out generated dialogue, followed by live latency/cost under realistic network conditions. Combat action selection is a separate existing Choice interface; this review experiment neither replaces authoritative geometry nor proves a combat OODA-loop improvement.

Clean `78ae2d4` [prepared requests](../fixtures/ai/atomic-review-prepared-v1.json) contain nine cases and36 questions, with zero reserved worker passes and zero inference calls. This is reviewable input evidence, not a model-quality result. The full130-test Rust suite, two offline Python budget regressions, clippy and independent core/worker reviews pass after the float/budget findings were fixed. Native/platform checks are reported in the PR.
