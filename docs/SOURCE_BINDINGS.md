# Source-backed binding geometry

Issue [#5](https://github.com/bobby/rithmatics/issues/5) now selects two-, four- and six-point binding circles alongside the separately labeled diameter-brace training adaptation. These layouts use the [downloaded original diagrams](DIAGRAM_REFERENCES.md). The circles' guide diameters/hexagon are implicit, not physical reinforcement.

## Play the selected constructions

In empty preparation, choose **Circle rules: 2-point / 4-point / 6-point bindings**. Draw a freehand circle and small scouts. Use **8 · Binding tether** to connect the circle to an unbound friendly scout's current outline. A moving scout can be stopped with Hold before drawing. The first accepted tether chooses the layout's rotation; subsequent attachments must respect the corresponding equally spaced points. No fixed north-facing orientation is imposed.

Blue crosses shown with the tether tool or arc inspection are view-only guides, computed by the core. They spend no chalk, add no material and cannot perfect a flawed circle. Physical diameter bracing is unavailable in this profile. The default diameter-brace adaptation remains available as a separate training choice, with its existing progression unlock.

The desktop sidebar scrolls when integrity feedback or dialogue exceeds the window height, matching the existing world-space panel's scrollable presentation. Scrolling issues no gameplay commands or chalk charges; combat continues unless paused.

One guard occupies a point; at most six scouts remain active. Attack/Hold remove a guard's binding. Destroyed guards are unlinked. These changes do not rotate the surviving circle's layout. Erasing/rebuilding or rematching creates a fresh circle; the selected pattern persists. Existing owner-based scout combat remains a demo adaptation, rather than a full implementation of the book's instruction glyph language.

The selected profile is public training configuration, pinned before drawing. It cannot be changed after paid marks, during a stroke or during combat. Tethers retain original sampled paths separately from their interpreted node/anchor relationships. A bound scout remains at its actual current position; binding does not teleport it.

## Integrity, cost and recognition feedback

Circle recognition retains the existing fitted-circle quality model, raw simple-boundary checks, size bounds and 48 stable world-angle arcs. Original irregular strokes are preserved. The node positions refer to that fitted circle; this remains a numerical gameplay approximation rather than a claim that the novel prescribes our fit.

Source-mode arc inspection also reports a finite-window local curvature estimate in inverse meters, computed from resampled three-point neighborhoods. Uncovered endpoint arcs remain unspecified. This diagnostic distinguishes straight/cornered regions without claiming a calibrated sensor estimate or silently changing the existing strength formula.

The source establishes that misplaced attachments weaken junctions. This opt-in profile translates that into an explicit adaptation: **an off-point tether junction halves that arc's capacity, without changing its geometric quality or accumulated damage**. Repeated contacts do not halve it again. Repair adds bounded material while retaining the junction flaw and existing damage. Rebuilding clears it. A capacity reduction below existing damage can itself end a duel; the before/after breach view labels the result as junction capacity loss rather than an incoming attack. Player HP is separate.

All illegal contacts in a completed tether are deduplicated and processed in stable arc order; encounter termination stops further activation. A tether with multiple otherwise legal circle contacts is not an accepted single attachment. Missing/occupied targets and other invalid tethers remain paid marks without binding a scout.

Numerical adaptation bands are 2 cm from the fitted circumference, 0.06 radians from a legal point, and 2 cm from the scout's actual outline. A contact within 0.001 of a 48-arc index boundary uses the upper bucket, wrapping at zero; this numerical tie rule prevents one endpoint/root rounding discrepancy from weakening adjacent arcs. It does not move input points. These are uncalibrated game thresholds, not measured tracking error or canonical tolerances.

Accepted circles report endpoint gap versus the closure limit and their geometrically weak arc. Circles/tethers near selected cutoffs show uncertainty feedback rather than an invented confidence probability. Synthetic fixtures distinguish bounded small jitter from deliberate local dents; neither is silently smoothed into a perfect construction. Ambiguity and physical tracking still require headset evaluation.

Tethers use the shared authoritative streamed-input accounting: at most 64 new points/chunk and 4,096/contact, cumulative fractional cost, no duplicate charges, no new magic on exhaustion/cancellation, and no activation before completion. Invalid geometry consumes accepted deposition; technical invalid input is rejected before spending. Bindings do not provide free support or a separate mana pool.

## Versions, AI and replay

`SelectBindingPatternV1` declares the profile; `BindingTetherV1`, optional `Defense.binding`, optional `State.binding_pattern` and default-false arc `weak_junction` retain the selected interpretation. Raw strokes, node IDs, anchors, scout IDs and accepted events survive checkpoint/reopen/full command replay. Rotation is chosen by the first accepted tether, never by a circle's arbitrary drawing start point.

These are additive domain-protocol-2 variants, separate from storage format 3. New executables replay older histories with absent binding fields and the exact original capacity/arc-assignment paths. Older executables cannot read new commands. The default training profile and all old prompt/request bodies remain pinned; no old history is relabeled as source-backed geometry. The supported save/replay domain remains the pinned native build/platform; compilation or fixed timesteps do not prove new cross-target bit identity.

Source-mode dialogue uses `binding-lessons-v1` / `binding-review-v1` catalogues through the existing versioned generation/review interfaces. Accepted profile/rotation/tether facts and applicable rules enter the context; physical-brace lessons are unavailable. The catalogues describe the actual numerical adaptation and distinguish a geometric breach from damage. Stale-context, typed-output, budget and duplicate checks remain authoritative. Contract-fixture generation/review tests prove plumbing, not LLM semantic quality. No new live inference or quality promotion is claimed.

## Acceptance evidence

| #5 criterion | Evidence |
| --- | --- |
| Closure, curvature/radius irregularity, gaps, intersections, selected internal constructions and legal points | Existing circle/simple-boundary fixtures plus `source_bindings` core tests cover the explicit implicit-point layouts, rotated tethers, legal/illegal contacts and rejected physical guide bracing. Nine-point/complex polygon layouts remain outside the selected subset. |
| Stable arcs and construction relationships through damage/repair | Retained node/arc/scout/anchor/stroke data, pinned rotation after release, local junction flags, material repair without damage reset and full-history replay tests. |
| Validity reasons, weak arc and ambiguity feedback | Circle and tether completion messages, near-cutoff warnings, guide-only overlays, source-aware arc colors/inspection and junction-versus-impact breach review. |
| Noise versus intentional flaws; no arbitrary polygon canon | Synthetic jitter/dent fixtures retain raw strokes and distinct local quality. Only the closed Two/Four/Six pattern enum is accepted; polygons do not infer binding layouts or support bonuses. |
| Headless valid/invalid, transforms and size bounds | Tests rotate/translate four radius cases, guard creation/interception without teleporting, streamed cancellation, capacity-loss breach, duplicate/restart/checkpoint and retained source dialogue contracts. |
| Core owns validity | `binding.rs` and `geometry.rs` use domain/glam values. Godot consumes guide points/arc IDs and submits ordinary commands; scene meshes and physics do not choose legal bindings. |

Run the full locked workspace suite and rebuilt strict native smoke using README commands. The source-binding marker is `RITHMATICS_SOURCE_BINDING_OK`; the complete smoke now has fourteen markers including process restart. Hardware tests remain unrun. Nine-point recognition, satellite ward networks, exact canonical strength/size formulas, full glyph programming and Forbiddance reflection are later implementations, not hidden parts of this selected binding profile.

## Refreshed ARM64 packages

Clean source `8b8bf2f` packages this implementation for both [Quest](../fixtures/platforms/source-binding-quest-arm64-v1.json) and [Android XR](../fixtures/platforms/source-binding-androidxr-arm64-v1.json). Signature, 16 KiB alignment, manifest/permission checks and exact packaged extension identity pass. The staged script matches this source. Both reuse the prior development signer; the earlier reports remain unchanged. These are debug install artifacts with an optimized native extension, not device-runtime evidence.

Local APKs are `/tmp/rithmatics-source-binding-quest-8b8bf2f/rithmatics.apk` and `/tmp/rithmatics-source-binding-androidxr-8b8bf2f/rithmatics.apk`; their SHA-256 identities are in the receipts. Rebuild with the existing [Quest](QUEST_EXPORT.md#build) or [Android XR](ANDROID_XR_EXPORT.md#build) commands, selecting fresh output directories. No suitable headset is available for installation, hand tracking or comfort validation.
