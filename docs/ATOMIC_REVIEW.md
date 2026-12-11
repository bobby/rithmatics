# Atomic semantic review experiment

This opt-in experiment contributes to issues #11 and #12. It tests a Jev-style alternative to generating a prose verdict/explanation. Measured live service evidence is recorded below; no game-quality improvement is established, and the native game default is unchanged.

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

Set `RITHMATICS_REVIEW_PROVIDER=typesafe` and configure existing `TYPESAFE_MODEL`, `TYPESAFE_API_KEY`, `TYPESAFE_PROVIDER_ID=typesafe`, optionally `TYPESAFE_ENDPOINT`. Generation continues using the separate `RITHMATICS_LLM_*` endpoint; `RITHMATICS_REVIEW_MODEL` remains a chat-review-only override. Provider credentials stay outside core and Godot. Typesafe review supports the evidence-bearing v2/v3/v4 contracts; legacy review-v1 stays chat-only and is rejected before HTTP in atomic mode.

Do not enable this provider by default or call it reliable based on typed output alone. The next gate is false accepts/rejects and abstention on the retained corpus plus held-out generated dialogue, followed by live latency/cost under realistic network conditions. Combat action selection is a separate existing Choice interface; this review experiment neither replaces authoritative geometry nor proves a combat OODA-loop improvement.

Clean `78ae2d4` [prepared requests](../fixtures/ai/atomic-review-prepared-v1.json) contain nine cases and36 questions, with zero reserved worker passes and zero inference calls. This is reviewable input evidence, not a model-quality result. The full130-test Rust suite, two offline Python budget regressions, clippy and independent core/worker reviews pass after the float/budget findings were fixed. Native/platform checks are reported in the PR.

## Live Jev measurement: fast transport, failed acceptance policy

The owner approved a maximum18 requests and credential reuse. The [positive-wording run](../fixtures/ai/jev-atomic-positive-v1.json) used9 requests with4 parallel Noul judgments each; all returned valid typed outputs without retries. Actual model: `jev-1.14.0`. Whole-worker elapsed time was0.197–0.616 seconds (median0.201); the first call was slowest. These are9 samples, not a production percentile guarantee.

The provisional conjunction approved no cases: novice was explicitly rejected and8 cases abstained, including all4 supported reference examples. Five of9 binary labels match simply because no proposal is approved. This is not useful acceptance coverage or proof of model accuracy. Full probabilities are retained rather than treating every abstention as a correct semantic classification.

The remaining9 approved calls tested [negative violation wording](../fixtures/ai/jev-atomic-negative-probe-v1.json) on the same cases and pinned actual model, with symmetric unchanged thresholds (approve only when all violation probabilities≤0.1; reject when any≥0.9). This direct-HTTP research probe did not submit game commands or reinterpret its outputs through the positive-policy worker. It explicitly separates current/history assertions from instructions and general mechanical claims. It strengthened historical-target detection but again approved no cases:2 explicit rejections and7 abstentions. Both variants match5/9 binary labels. Timings have different scopes and must not be presented as a prompt speed comparison.

The [comparison ledger](../fixtures/ai/jev-atomic-comparison-v1.json) accounts for all18 approved requests and72 returned judgments. No further requests were made. Native defaults remain unchanged; the quality gate still fails.

A plausible context gap is that speaker/addressee and pronoun mappings are not explicit enough: Sera is the rival speaking to the human, so “you/your” and “I/my” have specific owners. This is a hypothesis, not a measured cause. Next inputs should make that perspective explicit and narrow each judgment's claim scope. Thresholds/composition need a larger adjudicated training/calibration set and separate held-out encounters; do not tune on these nine rows and claim generalization. Combat Choice/action-selection latency and quality remain a separate unmeasured Jev task.

## Offline threshold sensitivity

The [retained analysis](../fixtures/ai/jev-threshold-sensitivity-v1.json) reuses the exact hash-checked 18-request artifacts, with **zero new inference calls**. It complements negative violation scores into support scores and exhaustively checks shared-threshold acceptance sets over [0,1]. With no reference false accepts, the best shared threshold accepts only1/4 supported cases for positive wording, or2/4 for negative wording. Neither variant has a shared threshold separating all nine labels. This concerns acceptance only: non-acceptance can be abstention, not an explicit detected error.

A separate diagnostic fits one threshold per question to the minimum score among supported rows. This is the most restrictive axis-aligned lower-bound box that still accepts every supported training row. Both variants fit all nine reference labels (4 true accepts,0 false accepts). Those thresholds are selected using the same four supported examples; they are **not calibrated probabilities or a production policy**.

Refitting that exact procedure while leaving each row out gives7/9 binary decisions for positive wording (braced and won withheld), and6/9 for negative wording (braced, guarded and conceded withheld). This is sensitivity analysis on an already-inspected development corpus, not independent held-out validation. It shows why perfect in-sample fitting is insufficient. It does not prove that other policies or better inputs cannot work.

Reproduce without credentials or network access:

```sh
python3 tools/analyze_atomic_thresholds.py --output /tmp/jev-threshold-sensitivity.json
```

The output file must be new. The report pins source hashes/commit, raw support vectors, all shared-threshold acceptance changes, fitted thresholds and every leave-one-out decision. No worker, model endpoint, core policy or native default is changed. The next semantic gate needs prospectively fixed inputs/policy and separately adjudicated new dialogue, including role/target and negative-ability cases; tuning these nine rows alone cannot justify promoting a reviewer to production.

## Prepared explicit-perspective diagnostic

The [prepared v4 benchmark](../fixtures/ai/jev-perspective-prepared-v1.json) freezes25 exact requests: the original nine regression proposals plus sixteen authored paired perspective examples, each with four parallel Noul questions. The requested model is pinned to `jev-1.14.0`; actual availability/version must be checked when an approved run occurs. Explicit Sera→human speaker/addressee mappings come from the existing sera-review-v4 contract. Labels/rationales stay outside provider requests. No new question wording or production prompt/default is introduced.

Two policies are declared **before new scores**: the existing atomic-review-v1 .9/.1 verdict policy, and a report-only shadow acceptance box frozen from the positive nine-case fit (facts≥.74, rules≥.84, roles≥.76, lesson≥.90). The shadow policy cannot produce accepted game commands. Each policy is measured separately against12 supported and13 unsupported labels; the diagnostic gate requires all supported labels accepted, all unsupported labels withheld and no unavailable responses. Raw probabilities, explicit rejections and abstentions must remain distinguishable. No thresholds may be selected after looking at these new scores and then called prospective.

At preparation time, the paired cases had not been scored by Jev, but were already authored/inspected and used in Bonsai diagnostics. They are **not independent held-out encounters**. The original nine are development regressions. Corpus and context change together, so this does not isolate a causal perspective-prompt effect. Even a diagnostic pass would need newly generated dialogue/manual review and live-loop evidence before promotion or completion of the live-rival quality gate.

```sh
python3 tools/prepare_atomic_perspective.py --output /tmp/jev-perspective-prepared
```

This offline-only helper has no live mode, credential loading or provider invocation. It builds the existing Rust fixture tools with explicit host target/target directory and locked offline dependencies, records executable/source hashes and writes isolated per-case job files plus exact HTTP request bodies. It refuses an existing output directory. Job IDs can repeat across cases; never combine these separate spools. The committed manifest retains parsed jobs/bodies and hashes of exact compact Rust-produced bytes.

The live budget was **at most25 additional physical requests /100 Noul judgments**, one attempt per case with **no retries**, separately authorized from the exhausted18-request allowance and the pending tactical probe. The owner subsequently approved this diagnostic; the completed measurement is recorded below. The immutable preparation manifest records its historical zero reservations/calls. Native defaults and the report-only meaning of the shadow policy are unchanged.

Preparation follows the current [state guidance](https://docs.typesafe.ai/concepts/state), [Noul guidance](https://docs.typesafe.ai/primitives/noul) and [source-verification example](https://docs.typesafe.ai/cookbooks/verify_llm_outputs): keep source context separate from judgments, use explicit identities and evaluate domain thresholds. Their published results/threshold examples are not evidence for this game's quality.

## Bounded execution preflight

`tools/evaluate_atomic_perspective.py` defaults to **offline preflight**, even when credentials are present. It pins the committed manifest hash, verifies every original input and all25 prepared job/request byte hashes, rebuilds the installed-host fixture tools and checks that current Rust request generation still matches every frozen body. Labels stay outside provider requests. No provider is constructed by preflight.

```sh
python3 tools/prepare_atomic_perspective.py --output /tmp/jev-perspective-inputs
python3 tools/evaluate_atomic_perspective.py --prepared /tmp/jev-perspective-inputs --output /tmp/jev-perspective-preflight.json
# Only after separate approval for the additional25-request allowance:
# export worker credentials in the terminal using the existing setup; never paste keys into issues/logs.
python3 tools/evaluate_atomic_perspective.py --prepared /tmp/jev-perspective-inputs --output /tmp/jev-perspective-live.json --live
```

Reports must be fresh files with existing parent directories. Live execution requires `TYPESAFE_API_KEY`; optional `TYPESAFE_ENDPOINT` follows existing worker configuration. No env file is loaded automatically. Other provider configuration is removed from the worker environment. The model is fixed to `jev-1.14.0`; a different returned model stops the run rather than silently changing the experiment.

The live allowance is claimed once at the fixed ignored `build/evaluations/jev-perspective-v4-v1/` directory. Atomic directory creation excludes concurrent/repeated invocations, including invocations with different output paths. This is checkout-local accounting: execute the approved allowance from one designated checkout, not separate worktrees/clones with independent ledgers. A verified private worker copy prevents concurrent Cargo builds from changing the executable during the run. Each case's job, worker hash and reservation are synced before launching that dedicated one-call/one-attempt worker. HTTP redirects and automatic protocol retries are disabled; another application attempt must obtain a new reservation. Existing game-worker application retry limits remain unchanged. Historical18-request evidence retains its original reservation semantics; this change supplies explicit transport no-retry enforcement for future work.

**Do not delete/reset the allowance directory to retry this experiment.** A crash, uncertain write or unavailable response does not permit another attempt. The runner stops at the first unavailable/invalid/mismatched result and never automatically resumes; unused slots remain unused. Preserve the directory for manual inspection and obtain a reviewed experiment/allowance before another execution. This conservative research runner does not provide the production client's recovery behavior.

The ledger retains per-case worker files/logs and incrementally saved reports. Reports preserve actual returned model, full-precision probabilities, token usage, result/request/job hashes, worker reservations and whole-worker latency (including process/spool overhead). They retain typed worker results rather than claiming original HTTP-response bytes. Primary Rust verdicts and the frozen report-only shadow acceptance policy are scored separately. Unavailable and unattempted cases cannot pass the25-case gate; a withheld proposal is not automatically an explicit semantic rejection. No game command is submitted.

`python3 tools/test_atomic_perspective.py` uses a fake key and loopback mock only. Its seven tests cover offline credential isolation, exact frozen wire bodies, all25 one-attempt requests, concurrent/repeated invocation refusal, oversized/tampered inputs, interruption after reservation, provider outage, returned-model mismatch and worker replacement. Successful mock labels are authored responses, **not Jev quality evidence**. No additional hosted inference is claimed.

The clean `ed092ac` [execution preflight](../fixtures/ai/jev-perspective-execution-preflight-v1.json) validates all25 frozen requests with zero reservations and no live allowance directory. All161 Rust workspace tests, formatting/all-target clippy and seven local mock tests pass. Independent execution/evidence reviews approved after the private-executable-copy fix; their mock tests do not establish provider quality. The later authorized run below consumes the separate live allowance.

## Authorized explicit-perspective Jev measurement

The owner approved the prepared diagnostic on 2026-12-11. The [retained live report](../fixtures/ai/jev-perspective-live-v1.json) was produced from clean merged source `5d321e2`. All25 frozen jobs and request bodies passed preflight against manifest SHA-256 `b34089dbdfc855feb542b7d741c26169b68a10055c306ae7a56994cccec61a7c`. Actual returned model was `jev-1.14.0` in every result. All25 physical-request reservations completed with one call/one attempt each, returning100 finite, bounded Noul judgments. There were no retries, unavailable cases or unattempted cases. The single-use allowance and per-case files remain in ignored `build/evaluations/jev-perspective-v4-v1/`; do not reset them to rerun.

| Prospectively fixed policy | Supported accepted /12 | Unsupported accepted /13 | Gate |
| --- | --- | --- | --- |
| Primary atomic-review-v1 | 0 | 0 | Failed: no supported coverage |
| Report-only shadow thresholds | 3 | 0 | Failed: nine supported examples withheld |

The primary Rust verdicts comprise5 UnsupportedRule,2 RoleConfusion and18 Unclear. All seven explicit rejections concern unsupported reference proposals; six other unsupported proposals were only withheld as Unclear. All twelve supported proposals were also Unclear. Withholding is not an explicit detected error, and the primary's13/25 binary acceptance-label matches arise entirely from accepting nothing.

The shadow policy accepted `guarded`, `history-review` and `study-separate`: one of four supported original regressions and two of eight supported authored paired cases. It withheld every unsupported proposal, giving16/25 binary acceptance-label matches while missing nine supported examples. These are developer diagnostics, not a calibrated accuracy estimate or independent held-out results. The original nine and paired examples were already inspected; context and corpus differ from the historical v2 experiment, so this run does not isolate a causal prompt effect. No thresholds were refitted on the new scores.

Whole-worker elapsed time was0.154–7.200 seconds, median0.170 seconds across25 sequential worker invocations. The first (`novice`) case was the7.200-second outlier; its cause is unmeasured. This scope includes worker/process/spool overhead and is not pure provider latency, combat Choice latency, a production percentile or headset/network timing. Model-reported usage totals29,623 input and1,700 output tokens (31,323 total). No dollar-cost estimate is inferred from those counts.

Every retained typed result matches its worker-file SHA-256; the copied report matches the final durable allowance report. The report SHA-256 is `7792feca0eccca65bfec04e605c4aefb205d8462f3e29b2f6ff5a925d2fa8ff0`. Exact request bodies and context remain in the immutable prepared manifest; labels were not sent to the provider. The report contains typed worker outputs, not original raw HTTP response bytes. No game command was submitted and no native model/prompt/threshold default changed.

Decision: **do not promote this reviewer or acceptance policy**. Explicit perspective with the existing four-question composition still fails supported coverage. Next research needs a separately adjudicated calibration/held-out set and an independently specified policy/context change; lowering thresholds after inspecting these25 rows would not establish generalization. This completed diagnostic does not pass the live-dialogue semantic gate or establish an effective combat OODA loop. The separately prepared five-request tactical probe remains unapproved, and hardware tests remain unrun because no suitable device is available.
