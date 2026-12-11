# Bounded Jev tactical-choice evaluation

This contributes to issues #11, #12 and #14. It evaluates the existing sera-v5 Choice interface, not dialogue verification, a learned world model or a production batching scheduler. Native game defaults and historical request bodies are unchanged.

## Fixtures and observability

The preparation driver creates four synthetic encounters through accepted commands: plain defense, bracing after a recorded probe, and held scouts on/off the probe's path. The bracing setup uses an explicitly labeled `synthetic-fixture-not-live` accepted model seed to establish the prior probe. That seed is not a real inference or evidence of learning. Setups are durable command histories; rollout events are declared counterfactuals, not fabricated claims about a real player.

Each fixture runs all three legal actions once, then advances six seconds with an idle human and no further rival decisions. Damage, first-damage timing, spending and raw events are retained locally. This is a counterfactual comparison under a declared future; it does not establish an optimal interactive policy. The plain/braced teaching preferences come from the existing prompt's declared teaching policy, not a damage-maximizing oracle.

The two scout placements produce **identical provider requests**, but the round probe inflicts zero versus three local damage. The current observation has scout counts, not positions. This demonstrates missing evidence for position-dependent reasoning, not a Jev mistake. It does not prove the best action must differ: the current action vocabulary also fixes targeting and all three on-line actions encounter the same guard. Do not score either case as positional understanding based on a guessed label.

## Prepare without calls

```sh
python3 tools/evaluate_jev_tactics.py --output /tmp/rithmatics-jev-tactics
```

The default builds locked, offline tools, creates fresh synthetic histories and exact production single-choice bodies, then prepares one four-question batch. It neither reads API credentials nor calls a provider. Output includes summaries plus complete local setup/rollout evidence. The Rust fixture tests prove the observation alias and authoritative action legality; Python tests exercise the whole five-request pipeline against a localhost mock, with no paid inference.

In the batch, every question explicitly selects its own `cases["name"]` context because question IDs are not instructions. All questions see the supplied state and answer independently ([TypeSafe state](https://docs.typesafe.ai/concepts/state), [parallel questions](https://docs.typesafe.ai/patterns/fan-out)). Criteria are the existing legal-action options. Choice confidence describes distribution concentration, not correctness or permission to act ([Choice contract](https://docs.typesafe.ai/primitives/choice)). Core validation remains authoritative.

## Proposed approved live probe

```sh
# Host environment only: TYPESAFE_API_KEY; optional TYPESAFE_ENDPOINT.
python3 tools/evaluate_jev_tactics.py --live --output /tmp/rithmatics-jev-tactics-live
```

This requires an additional approved budget. The earlier dialogue-review evaluation exhausted its 18-request cap. This probe reserves **at most five HTTP requests** before transport: four single-case requests, then one batch with four choices (eight judgments total). There are no retries or warmups. Each reservation is written before HTTP. A sixth request is refused. Only the official HTTPS endpoint or an explicit IPv4-loopback mock is accepted; redirects are refused. Bodies/responses have 32/64 KiB limits. Credentials are never part of state, archives or client configuration; a response echoing the key is not retained.

Real single-case responses use the existing worker parser and accepted CompleteAi path, checkpoint/full audit and reopen checks. Batched answers use the same typed/legal parser but remain diagnostic selections; no fake per-job ModelResult or duplicated batch token charge is invented. Aggregate API usage is recorded once per call. Unavailable/invalid cases are failures, not correct decisions. Request count is capped; a currency spending cap is not implemented.

Latency covers direct HTTP/TLS and response read, excluding worker startup, validation subprocesses, persistence and rendering. The logical clock is frozen at the decision tick. This does not prove a two-second realtime integration deadline. One batch sample cannot establish a latency distribution or isolate batching speed from changed context/cold-start effects. There is no dollar-cost estimate without actual usage/pricing evidence.

No new hosted Jev result is claimed. Before richer tactical quality claims, provide the missing visible spatial evidence through a new versioned observation and use broader, adjudicated scenarios. This benchmark alone cannot resolve dialogue semantics or complete #12.

Clean `47706ba` [prepared inputs and rollout summaries](../fixtures/ai/jev-tactic-prepared-v1.json) contain four single requests, one four-question batch and zero reserved calls. All 142 workspace tests passed before adding the exact prepared-body regression; targeted body checks and four Python budget/endpoint/privacy/loopback tests pass. Independent core and host-tool reviews approved. This remains preparation evidence, not hosted Jev performance.

An opt-in [sera-v11 spatial context](SPATIAL_TACTICS.md) now supplies the missing scout positions and action paths. This original prepared benchmark remains v5; no spatial live run or new paid request is implied.
