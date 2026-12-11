# Local rival inference evaluation

The first playable milestone remains open. Real local inference is opt-in; the scripted baseline remains available. Neither a chat choice model nor deterministic simulation rollout is advertised as a learned combat world model or a Jev classifier.

## Reproduce

Use an already downloaded local Ollama model and the repository's pinned Rust toolchain:

```sh
python3 tools/evaluate_local_rival.py --model command-r7b:latest --output /tmp/rithmatics-rival-run
```

The output directory must be new. This helper never downloads a model or uses a cloud tag/remote model proxy. It makes one short local warmup request and at most four local game requests; it does not retry failures. Normal tests, CI and starting Godot do not run this evaluation.

The Rust driver constructs a real circle, queues tactic/dialogue jobs at tick 180, accepts worker results through the local authority, restarts the journal and compares state. It then concedes, rematches, adds a brace and repeats. Context contains only accepted visible observations and persistent encounter counts. Exact HTTP request bodies, model digest, source commit/dirty flag, accepted outputs, token usage, response hashes and timings are recorded in `report.json`; the underlying journal and spools are retained beside it.

Each timing includes a whole worker process (startup, HTTP and durable output). The logical tick is held during inference. Compare tactical latency to the two-second client fallback, but do not call these results a realtime gameplay or hardware test. Four requests are a smoke sample, not a quality distribution or win-rate benchmark. No hosted inference fees are incurred; local compute/energy cost is not estimated.

## Prompt and validation

Historical `QueueAi` produces `sera-v2` forever. New `QueueAiVersioned` requests pin `sera-v3`, and unsupported versions are rejected before events. This permits new templates without changing old journal decisions. Recorded external outcomes replay without a provider.

V3 chat tactics choose one of the currently legal enum values. V3 dialogue selects one exact, authority-derived observation sentence and generates a lesson of at most 240 characters. A fabricated observation is rejected. The fact slot is deliberately constrained; the lesson remains generated language and needs semantic evaluation. Model identity, prompts and requests are recorded rather than treating a tag as immutable.

## Development evidence and remaining gate

Early unstructured runs with the installed `command-r7b:latest` and `dolphin-phi:latest` accepted and replayed real outputs but repeated the same tactic for plain/braced encounters and produced generic or unsupported dialogue. The smaller model's tactics were below one second; the larger model's were above two seconds. These observations motivated clearer v3 context and the grounded dialogue slot. Final versioned runs below were captured from clean implementation commit `a9526b0`; both source and exact request bodies are recorded. Subsequent changes only add these artifacts and retain a report on warmup failure.

Still required: measure current-template factual accuracy and lesson correctness, tactic variation across more player patterns, realtime acceptance versus fallback, model failure behavior, durable learned progression, and headset presentation. Jev has not been called and hosted provider compatibility/cost has not been measured. Do not close milestone #11/#12 from a successful local smoke alone.

The local endpoint follows [Ollama's OpenAI compatibility interface](https://docs.ollama.com/api/openai-compatibility). The worker supports independent dialogue/choice configuration; `RITHMATICS_TACTIC_PROVIDER=chat` requires only the configured LLM endpoint, while `typesafe` uses the separately configured Jev endpoint.

## Recorded v3 runs (2026-12-11)

| Model / artifact | Plain → braced tactic | Tactical process time | Dialogue process time | Accepted / replay |
| --- | --- | --- | --- | --- |
| [command-r7b](../fixtures/ai/command-r7b-local-v3.json) | ProbeWeakArc → PressureBrace | 2.5917 / 2.1666 s | 3.4287 / 3.4833 s | 4 / 4; both restarts match |
| [dolphin-phi](../fixtures/ai/dolphin-phi-local-v3.json) | SendChalkling → SendChalkling | 0.8231 / 0.4393 s | 0.9491 / 0.8234 s | 4 / 4; both restarts match |

R7B used 2,265 game-request tokens; Phi used 813. Warmup is excluded from those token sums and job timings. Model binary digests and requests are in the linked artifacts. These are eight actual local game inferences, not fixture-generated responses. All selected tactics were legal, and all selected observation sentences matched the supplied facts by construction.

R7B demonstrated context-dependent tactic variation in this small sample and produced useful brace advice. Its tactical jobs exceeded the current two-second client fallback deadline, so successful frozen-tick acceptance does **not** establish realtime rival participation. Phi met that timing in this sample but repeated its tactic; its braced lesson said “practicing with the player bracing you,” which is awkward and not a useful supported construction instruction. Neither model is selected as the completed demo's default.

Both models referenced current brace counts accurately through the constrained fact slot. Neither selected the completed-duel fact, so these runs establish persisted context and accepted-result replay, not convincing narrative memory/adaptation. V3 does not eliminate semantic errors in the generated lesson. Next steps are background decision scheduling/deadline evaluation, a broader pattern/lesson rubric, and progression grounded in accepted outcomes. Headset behavior, hosted provider failure/cost and Jev quality remain unmeasured.

## Wall-clock scheduling evaluation

```sh
python3 tools/evaluate_local_rival.py --realtime --output /tmp/rithmatics-rival-realtime
```

This POSIX-only mode runs a guarded worker process and advances the authority clock from monotonic wall time during tactical inference. It uses exactly the same scheduling policy and authority orchestration as the native client. Two encounters request actual local tactics, then pause for post-action dialogue; a third stops the worker and requires one fallback from one request. Requests/results, due/ready/action ticks, fallback status and restart equality are retained. One warmup and at most four successful-case game jobs are issued; the stopped-worker case makes no inference call. The frozen-clock mode above remains available for provider/grounding comparisons.

A development probe accepted R7B tactics while the clock advanced and produced a bounded fallback after the worker stopped. The clean-commit measurements below were recorded from `e80e251`; later edits only add the evidence and improve process cleanup on interruption. This does not prove headset frame cadence, arbitrary provider latency or quality across a campaign. Models remain outside damage authority and may fall back when observations change or requests miss the declared deadline.

### Recorded scheduled run

[Full R7B wall-clock artifact](../fixtures/ai/command-r7b-realtime-v3.json), clean source `e80e251`, same model digest as the frozen run:

| Encounter | Result first observed ready | Attack due / actual tick | Wall time to action | Outcome |
| --- | --- | --- | --- | --- |
| Plain circle | 146 | 180 / 183 | 3.0908 s | Model ProbeWeakArc |
| Braced rematch | 134 | 180 / 184 | 3.1118 s | Model PressureBrace |
| Worker stopped | No result | 180 / 300 | 5.0505 s | One baseline fallback from one request |

Ready results were held before their due turn. The two real model choices executed while the tactical clock advanced, rather than being accepted only with a frozen simulation. Each successful encounter also accepted a real post-action dialogue result while paused. The four game requests used 2,276 tokens; warmup is excluded. All three journal restarts reproduced the resulting state.

These measurements establish local headless runtime participation and the stopped-worker fallback on this machine. They do not establish headset frame timing, multi-user network behavior, arbitrary model latency or broad lesson quality. The generated braced lesson is loosely phrased; the exact observed brace-count sentence remains validated separately. A standalone process-lifecycle check confirmed that normal exit, timeout and Ctrl-C terminate the evaluator's owned driver/worker process group, including orphaned descendants. No model calls are needed for that cleanup check.
## Counterplay follow-up

The later [CounterplayV1 evaluation](RIVAL_COUNTERPLAY.md) records actual effects as well as tactic labels. V4 failed its variation gate; separately pinned v5 passed one plain→braced real-time comparison with round→saw attacks and an accepted previous-model-choice fact. Both artifacts are retained. The v5 braced dialogue lesson still implies an unsupported brace/scout interaction. These results supplement the earlier measurements above and do not establish broad model or narrative quality.
