# Local spatial-tactics experiment

Contributes to #11, #12 and #14. Decision: **do not promote this Bonsai configuration for realtime tactics**. The results do not establish spatial reasoning or compare tactical quality.

The [retained evidence](../fixtures/ai/bonsai25-spatial-tactics.json) contains two attempts using the owner-approved Bonsai2.5 27B weights/runtime, verified weight hash, constrained JSON, one GPU slot and reasoning off. This experiment used 8,192 context tokens, overriding the earlier review experiment's 4,096. No downloads or hosted/paid inference occurred. Both server processes were stopped.

| Attempt | Generation requests | Accepted/replayed | Outcome |
| --- | --- | --- | --- |
| Initial `697b3e0` | 8 | 2 v5 Probe choices | Six timeouts, including every v11 case. Server cancellation/prefill continued after timeouts, contaminating later queue timing. |
| Corrected `3df04c7` | 2 of at most 8 | 1 v5 Probe choice | v11 timed out; subsequent idle-status monitoring also timed out. Harness stopped before another inference. |

The three accepted HTTP latencies were approximately 5.46, 6.73 and 5.57 seconds, before parser/commit overhead. Logical time was frozen, so accepted/replayed choices are not proof that the model can meet the game's 180-tick lookahead plus 120-tick grace window. Unavailable requests are not incorrect tactic labels. No v11 response reached validation in either attempt.

This is ten generation requests across two separately recorded attempts, with no per-request retries. It is not eight independent trials: warm cache, first-request startup effects and the initial cancellation queue confound comparisons. The corrected attempt demonstrates fail-closed monitoring, not a completed four-case comparison. There are no calibrated optimal-action labels, broad latency distribution, or claims of model adaptation from this run. Braced setup memory is an explicitly synthetic seed, not prior live learning.

## Reproduce after the harness fixes

Start the already downloaded runtime bound to 127.0.0.1:8087, advertising `rithmatics-bonsai25-27b`, with `--ctx-size 8192 --parallel 1 --gpu-layers all --reasoning off --reasoning-max-tokens-floor 0 --min-p 0 --slots` and the pinned existing weights. The helper neither downloads files nor starts/stops a server.

```sh
python3 tools/evaluate_local_tactics.py \
  --model-path /tmp/rithmatics-bonsai25/Ternary-Bonsai-2.5-27B-PTQ1_0.gguf \
  --output /tmp/rithmatics-local-tactics-new
```

Use a fresh output directory. The final harness builds the three exact Rust examples offline/locked with an explicit host target and target directory, then records executable paths/hashes. It ignores ambient HTTP proxies. The initial attempt predates those automatic protections; matching source tools were manually built, but executable hashes were not captured then. The corrected attempt records hashes and had the default target directory; the subsequent explicit-target fix prevents environmental overrides in future runs. No attempt is silently relabeled as using later code.

Each case alternates v5/v11. The helper reserves at most eight calls, with no retries; a partial output must not be resumed. It verifies the local model alias and weight hash, waits for an idle slot before each call, and stops if monitoring fails or work does not drain within 60 seconds. The Python transport uses an eight-second **socket** timeout, which is distinct from the production Rust worker's total request deadline. Direct HTTP time excludes build, hash, idle wait, validation and persistence. An accepted response passes the real chat parser and CompleteAi path, checkpoint/full audit/reopen. Credentials are never read.

The next useful change is a more compact, still faithful spatial representation or an explicitly approved fast decision-provider evaluation. Repeating this unchanged configuration is not justified by these results. Native tactics and dialogue defaults remain unchanged; the first-playable milestone is incomplete.

Validation: both independent reviews approved the corrected harness and retained evidence. Explicit-host offline tool build, 20 worker contract tests, formatting/clippy and two Python proxy/preflight regressions and four legacy Choice/batch pipeline tests pass locally. No game-core or native-default behavior changed in this research follow-up.

A subsequent [lossless compact v12 experiment](COMPACT_SPATIAL_TACTICS.md) retains all visible values while reducing the measured request bodies by36–45%. Its first local request also timed out, and idle monitoring stopped the run before a second call. No v12 output, quality improvement or model promotion is established.
