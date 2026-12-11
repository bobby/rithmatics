# Native/WASM shared-core replay probe

This hardware-free experiment runs the actual `game_core` in two execution environments: a native executable and a `wasm32-unknown-unknown` module loaded by the installed Node runtime. It is a prerequisite diagnostic for backend/engine compatibility, not a SpacetimeDB module or multiplayer implementation.

```sh
python3 tools/evaluate_wasm_replay.py --require-match --output /tmp/rithmatics-wasm-replay
```

The command requires an existing Rust toolchain, the WASM target, Node with WebAssembly/BigInt support, and cached Cargo dependencies. It uses locked offline Cargo builds and downloads nothing. The isolated concrete probe package is under `experiments/wasm-replay`; its own lockfile pins transitive dependencies without adding backend libraries to the normal game workspace. Production core rules and native game defaults remain unchanged.

The driver builds four fixed traces from the existing original synthetic stroke fixtures:

- Streamed circle chunks, completion, a brace, a rival saw impact and paid repair.
- An out-of-order chunk rejected without changing state, cancellation retaining spending, and a separate new completed contact.
- A real breach, studying the accepted outcome, duplicate study, rematch and an unlocked paid brace; a further attack after the breach is intentionally rejected.
- Drawn scouts, round/saw waves, movement, local bites and rival actions.

Together these are61 commands. Every step records its request, accepted events or rejection, and full resulting state. Initial/final states are included. Native and WASM use identical input bytes and call the same rules code; no Node reimplementation of combat is involved. Node refuses modules with unexpected runtime imports. Buffer ownership is explicitly transferred and released, with input/command/output bounds. This ABI is solely a trusted local harness, not an untrusted-plugin host, a production network protocol or an engine API.

The report preserves source commit/dirty status, Rust and Node versions, host information, trace/module/output hashes, first differences, numeric differences and a separate decision/resource summary. `--require-match` writes the evidence and then fails on any value, serialized-output or summarized-behavior mismatch. Without that flag the tool is diagnostic and can record mismatches without asserting determinism. CI uses the strict flag and retains the trace, both outputs and report as an artifact.

Preliminary development runs matched exactly on native ARM64 and Node WASM on this Mac. A clean-source artifact is recorded after review. This does not establish universal cross-platform bit identity: other traces, builds, architectures and WASM runtimes need their own measurements. CI compares its native target against Node WASM on that CI machine; it is not automatically a cross-host output comparison. The logical fixed tick is necessary for replay but is not itself determinism evidence.

## SpacetimeDB boundary

The database evaluation remains incomplete. Its official2.18.0 runtime was identified, but automatic approval review rejected acquiring the isolated60MB runtime without explicit approval; nothing was downloaded. The Rust SDK is not cached. Approval is pending for a local-only runtime acquisition. Node execution cannot prove SDK/module imports, reducer transactions, subscriptions, caller filtering, durable restart or nested plugin execution. Keep those issue#13 requirements open and SpacetimeDB a candidate.
