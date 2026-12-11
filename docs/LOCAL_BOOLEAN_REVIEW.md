# Short-output local dialogue review

Contributes to #11/#12. Decision: **do not promote this task or model**. This
diagnostic does not satisfy the rival dialogue quality gate or justify a production reviewer promotion.

The hypothesis was that removing copied prose and generated assessments might
reduce the review task's output burden without losing its judgments. The new
task returns four booleans for factual support, rule consistency, role/target
clarity and selected-lesson alignment. A report-only conjunction accepts only
when all four are true. This is not a probability policy, an independent set of
model invocations or a new production contract.

## Actual result

The [clean fec6d33 report](../fixtures/ai/bonsai25-boolean-review-v1.json) records
nine actual local requests to the already downloaded Bonsai 2.5 27B GGUF, with
no retries, unavailable outputs, warmup request or hosted inference. All nine
outputs are structurally valid, with 31 reported completion tokens each. The
same weights/runtime, 4,096 context tokens, one GPU slot and reasoning-off
configuration are pinned in the [runtime receipt](../fixtures/ai/bonsai25-runtime.json).
The runtime binary hash was checked against that receipt before publication.
The owned server was stopped after the run.

The nine trusted-source/proposal message strings are unchanged from the prior
v4 corpus. New system instructions and output schema change together. These
are already inspected development regressions, not held-out cases, and this
does not isolate a causal effect of output length.

| Diagnostic | Binary matches | False accepts | Supported cases withheld |
| --- | --- | --- | --- |
| Prior Bonsai v4 prose review | 6/9 | 1 | 2 |
| Four-boolean task | 6/9 | 3 | 0 |

The new task accepts all four supported examples, but also approves the false
scout/wave denial (`plain`), mixed human-defensive/rival-attack target
(`damaged`), and Review-versus-Study mismatch (`lost`). It rejects `novice` and
`learned`. Binary correctness is the measured label scope; there are no
independently adjudicated per-axis labels. A valid boolean is not proof its
individual judgment is correct.

Direct HTTP latency was approximately 7.90–10.73 seconds, median 8.11. The first
case was cold and later cases reported 254 cached prompt tokens. This includes
local prefill/generation, excludes model startup and worker/authority/persistence,
and uses a 45-second socket timeout rather than a total deadline. Prior prose
artifacts measure whole-worker time with different retry behavior; these are
not an end-to-end speed comparison or a combat timing guarantee.

Shorter output did not resolve the known negative-capability error in this run.
Do not replace the production reviewer with this conjunction, weaken acceptance
to obtain more replies, or tune these same nine labels and call it generalization.
Keep separately approved Jev evaluation and newly generated/adjudicated dialogue
as the next semantic gates. No paid calls or model/default promotion occurred.

## Reproduction and boundaries

```sh
# No network access, credential reads or inference in default mode:
python3 tools/evaluate_local_boolean_review.py --output /tmp/rithmatics-boolean-prepared
# After starting the existing pinned server on IPv4 loopback:
python3 tools/evaluate_local_boolean_review.py --run-local \
  --model-path /tmp/rithmatics-bonsai25/Ternary-Bonsai-2.5-27B-PTQ1_0.gguf \
  --output /tmp/rithmatics-boolean-local-new
python3 tools/test_local_boolean_review.py
```

The helper never downloads or starts a model. It requires the pinned file hash
and advertised local alias; file hashing/alias matching is not server-side
attestation of loaded weights. Use the owned runtime and serving parameters in
the receipt. Requests reject remote origins, credentials in the URL and HTTP
redirects, and ignore ambient proxies. Labels stay outside request bodies. Each
fresh directory has at most nine generation requests, reserved before sending,
with no automatic retry or resume. This is a local research cap, not a paid
allowance ledger across separate directories. Model metadata checks are not
generation calls.

Reports retain exact request bodies/hashes, raw parsed responses, byte hashes,
token usage and direct HTTP timing; raw response bytes are also saved separately
in the run directory. No accepted game commands, new core rules or persisted
player state are created. Malformed/truncated/invalid output stops before another
generation request and records terminal unavailability. The subsequent review
fix validates null/malformed response shapes; the actual valid-output measurement
remains the original clean fec6d33 run, not a retroactively relabeled rerun.

Three offline/mock tests cover default network isolation, unchanged source
messages and label exclusion, fresh-directory refusal, endpoint/redirect bounds,
and terminal stop after null content or null JSON. They are transport/reporting
checks, not model-quality evidence.
