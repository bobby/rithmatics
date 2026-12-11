# Compact visible-slate tactical context

Contributes to #11/#12/#14. Opt-in **sera-v12** encodes the existing v11 visible
observation as tables. Native scheduling stays v5; v11 and all historical
request bodies remain pinned. This is not a learned world model or a dialogue
semantic fix. Model participation/latency must be measured separately.

## Contract

The authoritative core captures exactly the same observation as v11. Only the
worker's provider serialization changes. All 48 arcs, visible scouts and legal
candidate paths remain present, at their original f32 precision; there is no
rounding, geometric simplification, omitted arc or guessed future outcome.
Other observation fields and accepted memory remain unchanged.

`observed.spatial` contains circle `center`/`radius` and three tables. Each row
follows the corresponding named column list:

| Table | Columns |
| --- | --- |
| `arcs` | `index`, `point_xy_m`, `quality`, `support`, `remaining` |
| `scouts` | `id`, `owner`, `position_xy_m`, `radius_m` |
| `candidates` | `tactic`, `from_xy_m`, `to_xy_m`, `target_arc` |

Coordinate pairs remain `[x,y]` meters on the logical slate, +X right and +Y
toward Sera. Tables encode current visible geometry, not room tracking data,
hidden inventory, future orders or promised hits. Shortest typed f32 JSON avoids
widening coordinates into long f64 decimal text on the Choice path. Chat and
Choice receive the same compact observation. Prompt instructions explain the
tables and retain the disclosed CounterplayV1 actions and their counterplay.

Only CounterplayV1 tactic jobs can use v12. The worker refuses missing spatial
data. Authority still validates phase, context, resources, legal actions and
turn, recomputes targeting at execution, and records an accepted model choice
for the next rematch. Position aging follows the existing v11 bounded policy;
this transport does not introduce stronger freshness guarantees.

## Size and software checks

The clean e49d87c [prepared artifact](../fixtures/ai/compact-spatial-tactic-prepared-v1.json)
contains four accepted synthetic jobs and exact provider bodies, with zero calls.
They produce these byte sizes with
the same model aliases as the retained v11 preparation:

| Fixture | v11 Choice → v12 Choice | v11 chat → v12 chat |
| --- | --- | --- |
| Plain | 9,342 → 5,172 | 7,849 → 4,976 |
| Braced after probe | 9,378 → 5,208 | 7,889 → 5,016 |
| Scout on path | 9,451 → 5,221 | 7,941 → 5,027 |
| Scout off path | 9,450 → 5,223 | 7,943 → 5,029 |

This is roughly 36–45% fewer bytes, not a measured token or inference-time
improvement. Both representation and instruction wording change, so a later
model comparison would not isolate a single causal factor. Model aliases can
change total body sizes slightly.

Round-trip tests reconstruct every typed spatial field from each provider body
and compare the complete original observation. Other tests preserve the held
scout on/off-path distinction, actual attack paths, private-supply isolation,
pending-job checkpoint/full replay/reopen, accepted choice memory and old exact
requests. These checks do not establish model comprehension or tactical quality.

## Reproduce

```sh
# Accepted synthetic histories/rollouts only; no provider calls:
cargo run -p state_local --example tactic_choice_eval --locked -- prepare-compact /tmp/rithmatics-compact-prepared
# Use one generated history.ai/*.request.json path:
cargo run -p ai_worker --example request_fixture --locked -- JOB_JSON local-model
cargo run -p ai_worker --example request_fixture --locked -- JOB_JSON jev-latest --typesafe-tactic
cargo test -p state_local --example tactic_choice_eval --locked
```

For an explicitly local experiment, start the already downloaded hash-pinned
Bonsai runtime on 127.0.0.1:8087, advertising `rithmatics-bonsai25-27b`, with one
slot, reasoning off, `--reasoning-max-tokens-floor 0 --min-p 0 --slots` and the
recorded model weights. Then use:

```sh
python3 tools/evaluate_local_tactics.py --compact \
  --model-path /tmp/rithmatics-bonsai25/Ternary-Bonsai-2.5-27B-PTQ1_0.gguf \
  --output /tmp/rithmatics-compact-local-new
```

This mode permits four v12 generation requests, no retries, and does not repeat
the failed v11 experiment. It uses private verified copies of the built Rust
tools, bypasses ambient proxies, waits for an idle model slot before each call,
and checks actual parser/application/checkpoint/reopen behavior. Its eight-second
socket timeout is distinct from the production worker's total deadline. A
frozen game clock allows replay checks; it cannot establish realtime scheduling
or optimal interactive action selection. Keep the original synthetic prior
choice seed and idle-human rollout assumptions explicit.

No Jev call is authorized by this opt-in or by prior paid allowances. Prepared
Choice bodies are transport evidence only. Hardware and dialogue-quality gates
remain separate.
