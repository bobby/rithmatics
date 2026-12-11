# Simple-boundary circles

A degenerate freehand stroke can have one net turn and a plausible radius while still crossing itself. The legacy circle recognizer accepts a reproducible example made by reversing samples 40–51 of a 193-point circle. This matters because geometric topology, not a scalar health bar, determines a defense.

New Godot circle input uses the versioned `CircleSimpleV1` tool. It retains the existing fit, local quality, capacity, size and gap rules, then requires one simple closed boundary: nonadjacent segments may not cross, touch or overlap, and adjacent segments may not retrace each other. Repeated identical samples are harmless. Deliberately flawed but simple circles retain their original local quality and damage behavior; the check does not smooth or perfect a circle.

Topology checks the original deposited polyline, including detail shorter than a fit-resampling interval. Consecutive duplicate vertices are removed in a derived view. Endpoints within `radius × 0.00001` are joined by normalizing that derived endpoint; the maximum is 12.5 micrometers over the declared radius range. This handles floating-point closure noise, not measured tracking noise. Other gaps allowed by the existing closure tolerance get an explicit closing segment. The raw stroke and quality fit remain unchanged.

Finite input is bounded to 4,096 points. An axis-aligned bounding-box sweep prunes disjoint edge pairs; worst-case pair work remains bounded and quadratic. No provider, physics engine or render mesh decides validity. Runtime performance on target devices remains unmeasured.

Invalid completed geometry still consumes deposited chalk and stays visible, with a specific self-intersection message and no activated defense. Whole strokes and completed streamed strokes use the same recognizer. Interrupted/exhausted strokes retain their existing nonactivation rules.

## Compatibility and scope

Legacy `Tool::Circle` and `Defense::analyze` remain unchanged, including their old acceptance behavior, so historical command re-decision does not acquire stricter rules. `CircleSimpleV1` is an additive protocol-v2 tool variant, recorded with accepted strokes. Older binaries cannot read it. New native pointer/finger input selects it; core callers can still explicitly select the legacy tool. This is a versioned construction mode, not a global ban across all historical v2 inputs or a competitive client-version policy. Future shared encounters must declare their allowed construction versions.

This is a gameplay topology adaptation, not a verified canonical formula or a new inscribed-polygon/binding implementation. The canonical construction gate remains open.

## Validation

Regression scenarios cover reversed arcs, raw sub-resampling retraces, repeated samples, clockwise/counterclockwise input, local dents and small synthetic noise across sizes, the 4,096-point limit, paid whole/streamed invalid geometry, and mixed legacy/new-tool histories through checkpoint/reopen/full re-decision. Native smoke exercises actual circle-tool mapping, invalid feedback and a subsequent valid defense. Hardware tracking tolerances and usability remain unverified.


Local validation: all 140 workspace tests, formatting and clippy pass. Rebuilt strict Godot smoke prints all six required markers; seven pose scenarios match at fast/30/144 FPS and 16 negative runs fail closed. Pure-core WASM compilation passes. Independent geometry/authority and native-client simplification/code reviews approved.

A clean `92e4491` [release profile on macOS ARM64](../fixtures/geometry/simple-boundary-arm64.json) measures the whole recognizer, 100 iterations per fixture. Median times are 7.25 microseconds for a flawed 193-point circle and 81 microseconds for a simple 4,096-point circle; crossed fixtures also fail as expected. These four cases are not worst-case timing, headset frame pacing or cross-platform determinism evidence. Reproduce with `cargo run --release --locked -p state_local --example circle_topology_profile -- 100`.
