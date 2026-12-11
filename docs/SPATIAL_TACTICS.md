# Versioned visible-slate tactical context

Contributes to #11, #12 and #14. Opt-in `sera-v11` fixes a measured observation ambiguity. It is not a learned world model, tactical-quality result or dialogue-semantic fix. Native scheduling remains sera-v5; existing bodies/history remain pinned.

## Observation contract

Only a CounterplayV1 Tactic job can request this version, through `QueueAiVersioned` or `QueueTactic`. Its observation adds optional `spatial` data:

- Player circle center/radius and 48 indexed arc points with visible geometric quality, support and remaining resistance.
- Visible scout IDs, owners, current body centers and collision radii for both actors (at most six per actor).
- One initial path per legal tactic: starting point, target point and target arc. These use the same targeting calculation as authoritative combat. Scout paths start at the actual spawn point outside Sera's defense; waves start at the existing rival origin.

Coordinates are meters on the logical 2D slate, +X right and +Y toward Sera. They are not world poses, room meshes, anchors or physical location. The laboratory treats deposited slate geometry as visible, including numerical geometry analysis; this is a declared gameplay observation policy, not a claim about physical camera visibility/occlusion.

The observation excludes private supplies/loadout, camera data, future player orders, hidden scout attack timers and internal routes. It does not yet describe incoming projectiles or the whole combat world. Existing accepted memory and last model choice retain their meanings.

Paths and positions describe the observation tick, not promised hits, future damage or optimal actions. A model still selects only one of the legal tactic enums. Authority rechecks phase, resources, age, turn and existing construction/scout-count guards, then recomputes targeting at execution. Movement with unchanged counts does not by itself invalidate a result; positions can age during the existing bounded lookahead/grace window. No new rules, positional targeting permissions or staleness policy are silently introduced.

## Offline reproduction

```sh
cargo run -p state_local --example tactic_choice_eval --locked -- prepare-spatial /tmp/rithmatics-spatial-tactics
# Use a generated history.ai/*.request.json path from one case:
cargo run -p ai_worker --example request_fixture --locked -- JOB_JSON jev-latest --typesafe-tactic
cargo run -p ai_worker --example request_fixture --locked -- JOB_JSON local-model
```

Use a fresh directory. Preparation writes accepted synthetic setup histories and counterfactual one-action rollouts without credentials or provider calls. The braced fixture's prior model choice is an explicitly synthetic seed. These commands prepare the production Choice/chat bodies; they do not run models.

The original `prepare` command and Python five-request Jev benchmark remain sera-v5. Their pending paid-probe approval does not authorize a different spatial benchmark, new calls, or automatic model-default promotion. No spatial batching/scheduler is added here.

## Validation and remaining evidence

Tests compare on/off-path held scouts: legacy observations remain equal, spatial observations differ, and the unchanged round-wave outcomes remain zero versus three local damage. Candidate paths match real launched waves/scouts for all four fixtures. Private supply/loadout changes cannot change the queued observation. A pending spatial job, accepted recorded choice and final state survive checkpoint, full audit and reopen. Both provider request paths carry the typed context and parse legal results; old exact-body fixtures remain required.

These are software/transport tests. They do not establish that Jev or an LLM understands positions, chooses a better action, meets the realtime deadline, or behaves consistently across rematches. Broader adjudicated encounters and bounded live evaluation remain necessary before selecting a new default. All three fixed-target on-path actions may still encounter the same guard; distinguish missing observations from limited actions and from model errors.

Clean `c8002a6` [prepared evidence](../fixtures/ai/spatial-tactic-prepared-v1.json) records four accepted synthetic jobs and exact Choice/chat bodies. Choice requests are 9,342–9,451 bytes, below the existing 32 KiB request budget. Provider calls: zero. A regression pins all eight bodies. This size measurement covers these fixtures, not an arbitrary multi-case batch. Independent core/worker reviews approved after adding accepted-v11 choice-memory projection and rematch/replay coverage.

Final local checks: full locked workspace tests, formatting/clippy, pure-core WASM compilation, rebuilt eight-marker Godot smoke and seven pose scenarios at fast/30/144 FPS pass; 16 negative pose runs fail closed. These do not establish device tracking or cross-target bit identity.
