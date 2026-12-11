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

Early unstructured runs with the installed `command-r7b:latest` and `dolphin-phi:latest` accepted and replayed real outputs but repeated the same tactic for plain/braced encounters and produced generic or unsupported dialogue. The smaller model's tactics were below one second; the larger model's were above two seconds. These observations motivated clearer v3 context and the grounded dialogue slot. Final versioned run artifacts are published separately after the implementation commit is frozen.

Still required: measure current-template factual accuracy and lesson correctness, tactic variation across more player patterns, realtime acceptance versus fallback, model failure behavior, durable learned progression, and headset presentation. Jev has not been called and hosted provider compatibility/cost has not been measured. Do not close milestone #11/#12 from a successful local smoke alone.

The local endpoint follows [Ollama's OpenAI compatibility interface](https://docs.ollama.com/api/openai-compatibility). The worker supports independent dialogue/choice configuration; `RITHMATICS_TACTIC_PROVIDER=chat` requires only the configured LLM endpoint, while `typesafe` uses the separately configured Jev endpoint.
