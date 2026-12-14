# Rithmatics: game and technical design

Authoritative design, established 2026-12-10. Status: implementation in progress; first playable milestone remains incomplete. See [implementation evidence](docs/IMPLEMENTATION_STATUS.md) and the provisional [demo ruleset](docs/DEMO_RULES.md).

This document describes the intended product; the implementation ledger distinguishes verified functionality from planned work. **Decided** items reflect the owner's direction. **Proposed** items are defaults to test. **Open** items require evidence or a product decision. Update this document when decisions change; README.md and AGENTS.md summarize it.

## 1. Vision and decisions

Rithmatics is a first-person, freehand chalk-combat RPG inspired by Brandon Sanderson's *The Rithmatist*. Players prepare chalk, construct geometric defenses, launch waves, and create chalklings. Persistent AI rivals remember encounters and develop tactics. Wild chalklings offer asymmetric encounters. Shared spatial arenas eventually support co-located PvP and cooperation.

The defining experience is drawing a defense with a tracked finger, seeing an opponent exploit a specific weakness, and learning to construct something better. Generative systems must affect encounters and relationships, rather than merely vary descriptive text.

Decided:

- Godot 4 and godot-rust GDExtension (`gdext`) provide the client engine integration.
- Pure Rust game core uses `glam` for public mathematical types and `rapier3d` for appropriate physical interactions.
- Three architectural layers: engine adapter; engine-independent game core; state management and multiplayer backends.
- Primary input is freehand drawing with a computer-vision-tracked finger serving as chalk.
- Circle integrity, combining geometric analysis with accumulated damage, is the central combat mechanic.
- Chalk supply is the magic resource: no separate mana/manna pool. Player vitality/HP is separate.
- First experience: persistent AI rival duel; subsequently co-located PvP and cooperative combat.
- Models should discover combinations and logical extensions of the source rules. Wild chalklings do not require their own defensive circles.
- Target order: (1) Android XR/XREAL Aura and Quest/Quest 3; (2) Steam Frame and tethered display glasses; (3) Apple Vision Pro.
- The obsolete prototype has been removed from the working tree and remains in Git history. It establishes no architectural or dependency precedent.

The bounded SpacetimeDB evaluation defers adoption for the first demo; it remains a candidate network backend. Preserve event-sourced domain history and use CRDTs where concurrent collaborative edits need convergence. Rust is settled; Bevy and Zig are no longer competing implementation tracks.

## 2. Player experience

### World and session loop

Prepare in a safe area; obtain or craft chalk; choose supplies and constructions; explore; meet a rival or wild chalkling; fight; recover; study the encounter; unlock knowledge and change relationships.

Two presentation modes share one character and history:

- Third-person world/map: exploration, encounter discovery, social presence, preparation, quests, and safe areas.
- First-person combat: a stable chalk surface, direct drawing, defensive inspection, attacks, chalklings, and readable enemy intent.

The first slice uses a small authored hub and arena. A geographic world is a later milestone. Whether exploration uses fictional geography, real-world location, or both remains open. Phone map/companion support is a possible later client, not an initial combat requirement.

The implemented local adaptation now has a [criterion-by-criterion combat and scripted-loop audit](docs/LOCAL_DEMO_ACCEPTANCE.md). Native smoke verifies an earned breach, study unlock and paid rematch surviving a fresh Godot process with the exact saved projection. This is software integration evidence; actual Quest/Aura presentation/input and live rival semantic quality remain required for the first-playable release.

### Learning lifecycle and combat timing

The current playable demo is scoped to **turn-based training**. Ordinary launch enters safe green Practice; Start duel resets practice material and enters amber timed preparation (default 30 seconds, selectable duration). At zero, a valid completed circle starts red combat automatically; an unfinished/invalid defense offers retry without a loss. The player has one successful action and explicit End turn/Pass, with unlimited drawing/reading time. Each actor's action/pass advances a bounded two-second simulation window; Sera's thinking freezes physics and is bounded by fallback. State-specific controls, explicit actor labels, local accepted-effect feedback and interruption/restart recovery are required. See [the versioned contract](docs/TRAINING_LIFECYCLE.md); timing/budgets are provisional numerical adaptations, not source rules.

New training histories and tactic requests are explicitly versioned; existing real-time saves/requests retain their original rules. The ordinary client uses a separate training save without silently importing old progression. No hosted turn-mode assessment or headset usability result is established by historical real-time evidence.

Future onboarding: **turn-based tutorial → controlled slow real-time matches → dangerous exploration with real-time wild chalkling encounters**. Completion gates belong to accepted progression state; generated dialogue alone cannot unlock dangerous areas. Full story, graduation gates and wild encounters remain follow-on work.

### Desktop app lifecycle

The macOS demo's primary entry is the self-contained `.app`, which embeds and supervises its worker. Only the worker reads private provider settings outside the bundle. Ordinary app play uses configured Snap/Savant tactics and accepted-history post-duel conversation by default; the explicit Godot development path and historical prompt/rule versions remain available. Startup/configuration/failure/exhausted-call status is visible, and scripted play remains available. The owner process stops its child on exit; an orphan must not begin further provider calls. Durable per-spool budgets are never reset by launch/reconnect. Automated package validation uses mock endpoints and excludes ordinary credentials/saves; hosted semantic and hardware claims require separate evidence.

### Persistent rival

One recognizable rival has a name, motives, relationship state, a remembered history, and a bounded construction vocabulary. They observe player habits, adapt between encounters, converse about actual events, and offer lessons or rematches. Long-term knowledge and what the rival could observe during combat are separate. The rival must not inspect hidden inventory or privileged state to choose an attack.

Example: repeated investment in elaborate defenses prompts a rival to test early pressure. After the match, dialogue refers to the actual damaged arc and proposes a construction exercise. A later rematch tests whether the player learned it. Adaptation should preserve personality and reveal counterplay.

The owner-approved [v15 campaign assessment](docs/CAMPAIGN_EVALUATION.md#actual-result-and-decision) completed 26 requests over 0/3/8/16 synthetic encounters: all 16 authored labels match, three fresh chains are approved and novice guidance is withheld twice. Primary and independent inspection found no definite unsupported rule among five drafts, but temporal ambiguity, specific historical/relationship recall and native realtime quality remain unresolved. The allowance is closed and defaults remain experimental.

The new opt-in [v16 conversation slice](docs/RIVAL_CONVERSATION.md) makes intent explicit: current teaching, post-duel reflection or rematch preparation. Reflection/rematch select the latest accepted outcome/Study source and constrain both observation and lesson to it; phase and paused/unpaused state are supplied to generation/review. The player sees the remembered event and an applicable next step. Synthetic native/persistence checks establish the path; semantic recall and live-provider quality remain unverified. Older prompt versions/defaults and historical source decisions are preserved.

### Progression

Proposed growth emphasizes techniques: defensive constructions, valid binding arrangements, wave control, chalkling commands, chalk recipes, and analysis skills. Complexity brings construction time and resource costs as well as benefits. Unlocks should teach geometry before requiring it under pressure.

Implemented first slice: new native saves enroll in an apprenticeship with diameter bracing locked. Studying an accepted circle-breach outcome, win or loss, grants that existing technique once; concession and model text cannot grant it. The source encounter/arc and learned state survive rematch, checkpoint and restart. Locked whole/streamed attempts spend no chalk; unlocked bracing retains its original freehand validity and cost. Existing histories remain unrestricted unless explicitly enrolled during empty preparation. This is one bounded adaptation unlock, not the full growth tree. See [progression contract](docs/PROGRESSION.md).

Campaign equipment may carry advantages. Competitive rules should declare allowed constructions, chalk formulations, assistance settings, and progression normalization. Exact matchmaking and economy remain open.

## 3. Source rules and extensions

The owner-downloaded original JPGs are the authoritative diagram reference: see the [local diagram index and inspected-file hashes](docs/DIAGRAM_REFERENCES.md), including [two-/four-point circles](docs/the-rithmatist-interior-art_files/298px-Rithmatist_-_Circles.jpg) and [advanced bind points](docs/the-rithmatist-interior-art_files/298px-Rithmatist_-_Advanced_Bind_Points.jpg). Open those files directly rather than fetching the remote gallery or reading the saved HTML. Source layouts and numerical gameplay adaptations remain distinct.

Maintain a rule catalog with identifiers, source provenance, verification status, geometric constraints, interactions, and test fixtures. Distinguish:

1. Verified source behavior: supported by the book or authoritative material.
2. Gameplay adaptation: an explicit translation needed for input, timing, feedback, or multiplayer.
3. Logical extension: a new composition consistent with established primitives.
4. Experimental phenomenon: opt-in mechanics whose consistency or balance is still being studied.

Candidate primitives include Lines of Warding, Forbiddance, Vigor, and Making. Defensive constructions involve circle geometry, internal constructions, and binding relationships. Do not assume arbitrary inscribed polygons or evenly spaced points are valid canonical defenses. Round and saw-wave attacks are requested features; their terminology, distinction, and exact interactions need source verification before being labeled canon.

The [demo provenance ledger](docs/DEMO_RULES.md#provenance) records the directly checked primary-source scope separately from numerical adaptations. Exact complex-construction fixtures remain unresolved.

The selected source-backed construction subset is now implicit two-/four-/six-point binding geometry, with rotation fixed by a first accepted tether. The [binding contract](docs/SOURCE_BINDINGS.md) specifies recognition, retained topology, local junction weakness, source-mode dialogue and legacy compatibility. These profiles use source layout relationships with explicitly adapted tolerances/capacity penalties. The separately labeled physical diameter-brace training profile remains replayable; nine-point/satellite construction and exact canonical strength formulas remain future work.

Unverified formulas and invented recipes must remain labeled proposals. Record source references without copying substantial book text or illustrations. Branding, licensed assets, and public distribution rights remain a release-planning question; this design makes no claim of authorization.

## 4. Drawing and spatial interaction

### Input pipeline

Platform tracking → normalized pose samples → surface selection → fingertip projection → conservative noise filtering → stroke chunks → geometric analysis → accepted construction events.

Implemented demo protocol: a stroke has a stable ID, fixed tool and ordered chunks of at most 64 new points, with at most 4,096 points per contact. The authority connects each chunk to its accepted predecessor, commits deposited points and inventory spending together, and activates geometry only on explicit completion. Cost uses cumulative path length, carrying fractional millimeters between chunks so transport partitioning cannot change the price. The numeric accumulator rounds each segment to integer nanometers; this is an accounting representation, not a tracking-precision claim. Exhaustion clips the current segment and closes the incomplete stroke. Technical rejection charges none of the rejected chunk; cancellation/interruption retains all earlier accepted spending without activating new magic. Tracking discontinuity, focus loss, pause and encounter completion cancel unfinished contact. A restarted client explicitly cancels recovered contact rather than connecting it to a new finger position. Erasure remains a separate preparation action.

Use platform hand tracking first; a custom camera vision model is optional research. Each sample carries monotonic time, joint identity, pose, tracking validity/confidence where available, and coordinate-frame identity. No raw camera frames are required in the core.

Implemented input experiment: the native XR selector offers near-surface contact or near-surface contact gated by a left thumb/index pinch. Defaults remain provisional; no hardware winner is selected. Changing mode cancels paid contact and pauses an active duel. See [comparison contract](docs/HARDWARE_FREE_VALIDATION.md#chalk-engagement-comparison).

Proposed input: index fingertip near the drawing plane engages chalk; leaving a hysteresis band lifts it. Compare this with a deliberate non-drawing-hand gesture to engage/disengage. Avoid a gesture that occludes the drawing finger. Erasure is a separate intentional action. Validate seated/tabletop and floor-scale drawing before selecting defaults.

Filtering removes sensor noise without turning an irregular circle into a perfect circle. Show the interpreted stroke immediately. Tracking loss visibly lifts chalk, breaks the sample sequence, and requires reacquisition; never connect distant samples across a dropout. Local feedback is immediate while authoritative acceptance may lag.

The laboratory presents its existing controls on a world-space sidebar when XR is enabled. Fingertip contact maps to the same Godot controls; menu capture cancels unfinished chalk before dispatching actions. Tracking interruption cancels presses and requires a lift before retouch. An isolated desktop preview exercises this path without a runtime. Panel dimensions, placement and thresholds are provisional until device reach, readability and comfort are tested. See [spatial controls](docs/SPATIAL_CONTROLS.md).

Local laboratory interruption policy: application focus loss and unavailable XR input cancel contact and authoritatively pause an active duel. Return/reacquisition never resumes automatically; Start/Resume requires available input. Runtime session loss/recenter invalidates input but does not change authoritative surface geometry. This single-player policy does not grant multiplayer clients pause authority. See [tracking recovery](docs/TRACKING_RECOVERY.md).

The opt-in version2 pose-replay harness exercises waves, scout orders and damaged-arc repair through normalized fingertip input with explicit logical ticks. Full snapshots/checkpoints are compared across rendering cadences; synthetic results do not calibrate real tracking or prove cross-platform identity. See [hardware-free validation](docs/HARDWARE_FREE_VALIDATION.md#synthetic-combat-traces-format2).

Opt-in [local aggregate diagnostics](docs/SESSION_DIAGNOSTICS.md) prepare process-frame and input-interruption measurements without retaining poses, room data or player identifiers. They remain outside the core/history and do not substitute for physical latency, jitter, drift or comfort measurements.

### Coordinates and surfaces

Use meters and seconds. Define a versioned right-handed core coordinate convention: +Y up, -Z forward, +X right. A combat surface has an origin, orthonormal tangent basis `(u, v)`, normal, stable ID, boundary, and revision. Its two-dimensional coordinates express chalk geometry independently of the rendered room.

The adapter converts Godot/platform types to core types once at the boundary. Rapier/nalgebra conversion helpers remain private to the physics implementation. Anchor handles, tracking-origin changes, and native resources stay in the adapter; core receives identifiers and normalized values.

Physical planes seed arena placement. Once accepted, logical arena geometry is authoritative; changing room meshes must not silently alter defenses. Relocalization changes the render-space mapping, not logical chalk coordinates. Large alignment errors require recalibration with visible feedback.

The laboratory now supports session-local horizontal slate placement from the current view, followed by bounded height/distance/yaw nudges. It cancels contact and pauses an active duel before changing the render mapping; accepted logical geometry remains unchanged. This is virtual placement, not physical plane discovery or an anchor, and its initial bounds are unverified on hardware. See [placement contract](docs/SLATE_PLACEMENT.md).

### Device capabilities

Negotiate head position/orientation tracking, hand joints, confidence, planes, scene mesh, anchors, passthrough, and shared alignment independently. A plane is not an anchor; an anchor is not a mesh. Core OpenXR availability does not imply every extension exists.

Display-only or 3DoF glasses need a desktop pointer/controller input path and a declared limited presentation mode. They cannot be advertised as tracked-finger spatial combat devices without the missing tracking hardware and runtime. Developer pointer input and recorded pose replay are required for development without new hardware.

The laboratory now accepts bounded version-1 normalized fingertip traces through the tracked-hand drawing/deposition path, with separate playback and sample timestamps for stale/dropout fixtures. Synthetic fast/30/144 FPS replays compare accepted snapshots; an unfinished contact is canceled at EOF rather than activated. Replay starts after native pose/anchor-to-arena conversion and does not establish device tracking support. See [hardware-free validation](docs/HARDWARE_FREE_VALIDATION.md) for the schema and simulator limitations.

## 5. Combat: geometry is the defense

### Circle representation

Keep the sampled stroke, interpreted geometric construction, topology/binding graph, and local damage field. Rendering meshes are derived outputs, never the source of combat truth. Analyze closure, local curvature/radius variation, intersections, supported construction relationships, and rule-specific bind points. Exact quality functions and thresholds require canon review and playtesting. New native circles use the additive CircleSimpleV1 mode: raw boundary crossings, self-touching and retracing prevent activation without refunding chalk. Legacy Circle inputs retain their historical interpretation. The fit and local quality are unchanged; this topology adaptation is not a canonical construction. See [versioned simple-boundary validation](docs/SIMPLE_BOUNDARY.md).

Proposed model: partition the circle into stable arc segments. Each segment has geometric quality `q`, construction support `s`, deposited material `m`, and damage `d`. An illustrative local remaining resistance is:

`R(segment) = max(0, capacity(q, s, m, chalk_properties) - d)`

This is a design shape, not a canonical equation. Internal constructions affect capacity through verified relationships, not generic polygon bonuses. A global UI summary may aid readability, but one HP bar must not replace spatial damage resolution.

Attacks target positions; local resistance and connectivity determine damage, reflection, passage, or breach. A zero-resistance segment becomes a breach only when the configured gap/connectivity rule is met. Distinguish pre-existing gaps, valid closed circles, partial constructions, and damage-created openings. Repair adds new material and changes local topology; retracing cannot reset damage for free.

Inspecting a defense should explain the threatened arc, the geometric weakness, and damage already suffered. In-match feedback should remain readable without exposing all opponent information. Post-match replay can provide a detailed learning view.

The laboratory offers explicit read-only arc inspection for live and historical views. A player selects a drawn edge to see accepted local quality, material, support, capacity, damage and remaining resistance. Input picking and highlighting are presentation only; entering inspection cancels unfinished contact and does not pause combat. See [inspection contract](docs/ARC_INSPECTION.md).

### Attacks and resolution

Wave strokes determine a constrained trajectory/profile; validated rule definitions determine interactions. Chalklings have a geometric footprint, appearance, behavior, commands, attachments, and permitted attacks. Their authoritative footprint and capabilities come from validated data, independently of generated artwork.

Use explicit 2D chalk-surface geometry for circle topology and intersections. Rapier3D handles suitable movement, scene queries, and volumetric interactions; rigid-body collisions do not define bind-point validity or circle integrity. Constrain planar agents to their logical surface. Whether advanced encounters span multiple surfaces is open.

Combat advances at a fixed logical timestep. Proposed initial simulation target: 60 Hz locally; benchmark authoritative scheduling before setting network rates. Rendering and XR pose updates run at device cadence. Accepted inputs are ordered per encounter, with stable tie-breaking. The authority decides damage, resource consumption, rewards, and outcomes.

### Chalk, vitality, and preparation

Chalk is both inventory and magical capacity. Players buy it using in-game currency or craft it before leaving safe areas. Real-money sales are not decided. No separate regenerating magic meter exists.

Proposed consumption depends on accepted stroke length, deposition/width, and formulation. Server validation checks available quantity and deducts it atomically with accepted stroke events. Chunk long strokes so chalk can run out mid-drawing; local prediction displays provisional consumption. Define refunds for rejected technical input separately from intentional cancellation. Duplicate commands must not consume chalk twice.

Implemented training preparation offers ordinary chalk at 20 m, 10 m or 5 m supply, chosen before drawing and retained across refill/rematch/restart. The versioned closed catalogue accepts only OrdinaryV1 and the three declared supply presets; no arbitrary numeric buff payload can change rules. Existing histories without a selection retain 20 m. All choices have identical cost and geometric behavior. See [loadout contract](docs/TRAINING_LOADOUT.md).

Candidate formulations, explicitly non-canonical: durable chalk resists abrasion but costs more material; quick-mark chalk deposits faster but wears sooner; binding chalk supports certain attachments at the expense of other uses. Recipes carry bounded properties and compatibility rules. Bonuses cannot make invalid geometry valid or eliminate all counterplay. Durability, rarity, recipe costs, carrying capacity, switching, and recovery are open balancing choices.

Player HP represents harm after exposure or a creature's permitted attack. Circle breaches create vulnerability; a duel may instead end at a defined breach condition. Do not equate every loss with HP depletion. Training provides plentiful chalk so poverty cannot prevent learning. Exhausted expedition supplies should permit retreat/recovery; exact defeat penalties remain open. No stamina pool is initially required.

## 6. Wild chalklings and afflictions

Wild chalklings have no required warding circle. They possess bodies or formations with observable vulnerabilities, behaviors, health/resilience, and bounded abilities. Players fight them using chalk constructions, waves, and summoned chalklings. Proposed species include eraser swarms, burrowers, mimics, resource leeches, and coordinated colonies.

Each creature definition declares movement constraints, attack telegraphs, affected player metrics, defenses/counters, spawn context, rewards, and a difficulty budget. Resource drains consume declared chalk quantities; they do not introduce a hidden mana pool. Cooperative encounters can require containment, interception, and construction roles.

Temporary effects might reduce a declared chalk property, disrupt a binding, or alter a creature's behavior toward the player. Persistent effects create treatment, research, or recovery goals. Permanent debuffs were requested as a possibility, not accepted as a default: scope, consent, recoverability, and competitive treatment remain open. Never implement difficulty by corrupting pose tracking or hiding what the player actually drew.

Generated creatures must pass validity, solvability, resource-budget, and counterplay checks. Generation cannot introduce unavoidable permanent harm into an otherwise ordinary encounter.

## 7. Generative intelligence

### Model roles

| System | Responsibility | Committed output |
| --- | --- | --- |
| LLM | Dialogue, motives, lessons, quests, encounter and code proposals | Validated dialogue/story/behavior artifacts |
| Jev-style decision model | Semantic interpretation, relationship signals, branch selection, tactical option selection | Typed decision with context/version |
| Learned combat world model | Predict transitions/outcomes and guide planning | Proposed action or evaluated trajectory |
| Art model | Chalkling appearances, motifs, visual studies | Cached asset with provenance and fixed gameplay footprint |
| Deterministic simulation | Evaluate legal actions, geometry, damage, resources, outcomes | Authoritative events |

Models are genuine gameplay participants. A behavior-tree fallback keeps encounters available during failures, but is not the long-term replacement for model-driven opponents. The demo schedules tactical jobs up to 180 logical ticks before their pinned attack turn. Ready results wait until due time; they cannot execute early. The authority rejects a changed turn, changed visible construction, or a result past the 120-tick grace window. A durable per-turn failure marker prevents repeated requests from extending the same turn indefinitely. Core policy and local-authority orchestration are shared by Godot and wall-clock evaluation, with the clock advancing independently of inference. Legacy unscheduled commands retain their original validation/replay behavior. Cloud inference runs outside the render loop and authoritative transaction. Decision cadence is independently budgeted; no provider latency is assumed to meet a combat tick.

### Runtime and memory

Provide typed observations containing visible geometry, recent actions, personality, relevant memory, and legal action candidates. Validate model proposals against current state, stale-state limits, construction vocabulary, and resource constraints. Queue accepted commands; never give a model direct state/database mutation rights.

Rival memory combines immutable encounter evidence, structured relationship facts, and replaceable summaries. Record whether an assertion is observed fact, rival belief, or generated hypothesis. Quest promises and relationship transitions require accepted events. Private player information must not enter another player's model context.

External jobs use stable job IDs, bounded retries/deadlines, context revisions, and deduplication. New clients request an explicit supported prompt version. Legacy `QueueAi` remains pinned to `sera-v2`; `QueueAiVersioned` pins new jobs to `sera-v3` without changing historical command decisions. Provider templates are selected by the recorded version, and accepted outputs replay without inference. An AI request is durably recorded with the state transition that requests it; a worker performs inference and submits a result command. Reject or replan stale results. Record provider/model identifiers, prompt/schema versions, artifact hashes, and accepted outputs. Keep credentials outside clients and durable player-visible records.

### Discovery and learned world models

Native generation now uses `sera-v8` with a separate `sera-review-v2` classification job over core-owned `demo-lessons-v2` rules. Draft prose is recorded as a proposal and remains hidden until a Supported review. Rejection permits one reviewed revision, with the entire remaining job chain reserved against encounter limits. Worker requests remain one call per job/attempt and ready tactics receive priority between stages. A model verdict is fallible; measure false accepts/rejects against recorded failures and inspect accepted prose. See [reviewed dialogue](docs/REVIEWED_DIALOGUE.md). Historical source-checked v6 remains replayable.

The earlier source-checked `sera-v6` contract introduced a teaching context: exact accepted facts plus applicable `demo-lessons-v1` rules. The model chooses sources and generates fresh prose; the core validates source membership and rejects a changed teaching context. The UI displays the referenced training rule beside the response. Typed sources distinguish accepted facts/rules from generated narration, but do not establish prose correctness; evaluate semantic contradictions explicitly. Historical v2–v5 templates and tactical decisions remain pinned. See [guided dialogue](docs/GUIDED_DIALOGUE.md).

New native-client training duels explicitly pin `CounterplayV1`, an adaptation profile that maps brace pressure to the existing slower/heavier saw wave while retaining the quick round probe and moving scout. The profile is disclosed before combat and included in accepted history, snapshots and model observations. Its jobs use `sera-v5`; historical starts and v2/v3 prompts keep their old behavior. Evaluation records actual tactical effects and requires variation across two player patterns, rather than treating different labels as sufficient. See [rival profiles and verification](docs/RIVAL_COUNTERPLAY.md). This does not complete progression or prove broad model quality.

Generation loop: observe → propose a combination/extension → validate its rule relationships → simulate counterplay → evaluate → introduce a versioned artifact through an encounter → review player outcomes.

Train/evaluate combat models using accepted input/event trajectories, ruleset versions, and snapshots. Compare learned predictions with authoritative simulation, measuring outcome error, illegal proposals, win-rate distribution, exploitability, and inference latency/cost. Begin with bounded horizons and legal action spaces. Learned predictions guide behavior; multiplayer collision and damage remain authoritative.

Pin encounter rules and artifacts at start. Newly generated mechanics enter later encounters or explicitly announced phase transitions, not silent mid-match rule changes. Competitive rulesets admit reviewed versions; campaign experimental encounters can accept broader generation after validation.

Track narrative contradiction rate, memory accuracy, repeated encounters, tactical diversity, solvability, latency, and cost per player session. No fixed provider or model version is settled. The local worker now offers either Jev choice classification or a chat model constrained to the same legal tactic enum. A chat model is not advertised as a System One classifier. Opt-in local evaluation compares plain and braced defenses across an actual rematch and replays accepted model outputs. V3 dialogue lets the model select an exact sentence from observed facts and generate a bounded practical lesson; this constrains the factual reference but does not prove semantic correctness of the lesson. See [evaluation evidence](docs/LOCAL_RIVAL_EVALUATION.md). AI costs require per-session caps, caching, cancellation, and graceful fallback behavior. Offline training and cached conversations may work; fresh hosted generation requires connectivity.

## 8. Three-layer Rust architecture

The core mediates between engine presentation/input and persistence/multiplayer. It depends on neither.

```text
Layer 1: Godot scenes + engine_adapter (gdext)
                   | normalized input / render descriptions
                   v
Layer 2: game_core + protocol + plugin contracts
                   ^ commands / events / snapshots / AI proposals
                   |
Layer 3: state_local | state_spacetimedb | AI/plugin workers
```

Arrows express data flow; compile-time dependencies point from adapters/backends toward the core. A composition root connects them through core-defined interfaces. No circular dependencies.

Workspace plan (game_core, engine_adapter, state_local and ai_worker are implemented; other crates remain proposed):

```text
Cargo.toml
crates/
  game_core/          # rules, geometry, physics, state transitions, AI contracts
  game_protocol/      # engine/backend-independent wire and event types
  engine_adapter/     # Godot GDExtension, XR input, rendering/audio binding
  state_local/        # local authority, durable journals/snapshots, test backend
  state_spacetimedb/  # optional database module + client integration
  plugin_api/        # versioned capability/schema definitions
  plugin_host/       # execution host; target-specific runtime behind interface
  ai_worker/         # provider I/O, generation and evaluation jobs
godot/               # scenes, resources, export presets, extension descriptors
fixtures/            # strokes, pose traces, replay histories, rules examples
tools/               # build/export/replay helpers
```

The logical layers may contain multiple crates. Start with the minimum useful crates rather than empty scaffolding. `game_core` remains headless and usable in tests, local authority, and network authority. Its AI and plugin interfaces consume explicit values; HTTP, async runtimes, filesystem access, Godot objects, and SpacetimeDB types live outside it. `game_protocol` is a shared leaf and must not depend back on core implementations.

### Engine adapter

Read poses, joint tracking, planes, anchors, and scene meshes through Godot XR APIs/platform bridges. Normalize them, invoke local core processing, route commands through the selected backend, and apply output descriptions to scenes. Keep Godot lifecycle/threading and resource ownership here. Thin GDScript for scene/UI glue is permitted; game rules stay in Rust.

The provider abstraction is XR-neutral: OpenXR is the route for applicable Android/Quest/Steam runtimes, while visionOS uses the supported Godot/Apple path. Do not build a second competing raw OpenXR session beside Godot's session. Vendor extensions belong behind capability checks.

### Game core

Own geometric analysis, surface coordinates, combat semantics, chalk accounting, HP/effects, progression rules, legal AI actions, and plugin output validation. Expose explicit commands, accepted events, state transitions, and render/query descriptions. Inject time, random seeds, and externally generated results; do not read wall-clock time or perform provider calls implicitly.

Use `glam` at boundaries and isolate Rapier's mathematical types internally. Avoid exposing either Godot or backend SDK structures in core interfaces. Separate serializable domain state from runtime physics caches. Reconstruct caches with stable ordering. Version snapshots, rules, geometry algorithms, and content artifacts.

### State management and multiplayer

Own authentication, authorization, transport, durable event sequencing, snapshots, projection delivery, matchmaking/presence, and authoritative simulation hosting. Backend SDK details remain here. Local and remote authorities use the same game rules; local development must not require cloud services.

SpacetimeDB remains a candidate remote implementation, with adoption deferred for the first demo. The [local evaluation](docs/SPACETIMEDB_FEASIBILITY.md) verifies pinned Rust module/client compatibility, transactional state/history, scheduled combat, filtered subscriptions and graceful recovery. Validate compact replication, remote/load/crash behavior, archival, deployment licensing and operating cost before adoption. A shared core must compile for its WASM environment; a native dynamic plugin runtime is not assumed available inside a database module.

## 9. Events, replication, and CRDTs

### Domain history and projections

An accepted command validates authority, expected state, geometry, and inventory. The authority appends events and updates projections atomically. Events include event ID, stream ID, sequence, schema version, logical tick, actor, command/idempotency ID, causation/correlation, and ruleset/artifact references.

Candidate events: `StrokeChunkAccepted`, `StrokeCompleted`, `ConstructionRecognized`, `ChalkConsumed`, `ChalklingBound`, `ArcDamaged`, `CircleBreached`, `VitalityChanged`, `AfflictionApplied`, `EncounterEnded`, and `RivalMemoryUpdated`. Names are provisional. Several events may belong to one command transaction. Preserve commands and canonical stroke data as required for simulation replay.

The local demo backend uses storage format 3, independently of domain protocol/ruleset v2. It checkpoints after 128 accepted command batches into a state plus event/batch/tick cursor, then replays only the subsequent tail on restart. Prefix batches remain immutable checksum-verified segments for idempotency and learning replay. Successful empty-event commands advance the batch cursor even when event revision is unchanged. A checksummed manifest references the checkpoint, archives and tail; new archives are synced before atomic manifest replacement. An uncertain post-rename directory sync stops writes until reopen. Existing format-2 journals are fully re-decided on initial load and copied verbatim to a legacy archive before the first upgrade commit. Same-platform pinned-build recovery is the supported domain; checkpoint platform/schema/rules mismatches fail visibly. Full audit remains available through `journal_audit` without provider calls. See [storage format and trust boundary](docs/LOCAL_STORAGE.md).

SpacetimeDB's recovery commit log is not the domain event model. Its subscriptions deliver current synchronized views; they are not a substitute for durable catch-up of narrative/combat history. Explicit events and stream cursors support replay, workers, and consumers. Bound hot-table history with archival/checkpoint policies; validate before deleting or migrating records.

Use per-encounter ordering rather than a global world sequence. Inventory and cross-encounter rewards need a transaction boundary that prevents double spending/claiming. Rejected inputs do not produce accepted gameplay effects. Retried command IDs return the existing result. External jobs use an outbox/job table and idempotent result application; do not claim exactly-once network delivery.

### Replication

Send bounded stroke chunks and interpreted geometry; do not replicate raw camera feeds or every hand joint at display frequency. Predict drawing locally, reconcile canonical strokes, interpolate remote entities, and show provisional resource changes. Authority timestamps/order inputs and bounds late-input policy. Do not let client clocks or arbitrary backdating determine hits.

Subscriptions expose only relevant arena/public information and private owner views. Reconnect fetches a consistent snapshot/cursor and subsequent changes, with gap detection. Disconnect handling differs by solo training, campaign, and competitive mode; define grace periods and outcomes before PvP release.

### CRDT scope

Use convergent documents for collaborative construction notebooks, annotations, and non-authoritative planning. A potential stroke set uses stable IDs and explicit removal semantics. Choose a CRDT implementation only after specifying offline, deletion, history, and conflict requirements.

Combat outcomes, HP, inventory spending, rewards, and irreversible afflictions require authoritative validation. A cooperative construction can merge editing intent, then submit a versioned snapshot for atomic validation and activation. Concurrent erasure and placement need declared combat ordering even if their planning document converges.

### Co-location

Session membership and shared spatial alignment are separate. Establish a common logical arena, calibrate each device's local-to-arena transform, and validate alignment using known reference points or supported shared anchors. Never assume anchors are interoperable across vendors. Track drift and invalidate/recalibrate bad mappings without moving authoritative chalk. Local-network authority is a later option requiring explicit trust and result-persistence policy; co-location initially may still use an online authority.

## 10. WASM extensibility

Support user-written and model-generated plugins for encounter logic, bounded chalkling behavior, lessons, and proposed rule extensions. Generation happens outside authoritative combat. Artifacts receive content hashes, API versions, provenance, capabilities, resource budgets, and compatibility metadata.

Pipeline: generate/upload → build → inspect imports → validate schemas/capabilities → execute in isolation → run simulation/counterplay fixtures → approve for an allowed ruleset → activate at a declared boundary. Never execute generated native libraries or give plugins direct database mutation, camera, filesystem, or network access by default.

The host exposes observations and bounded requests for legal actions/effects. Enforce fuel/instruction or time budgets, memory/output limits, deterministic host calls, and cancellation. A trap or timeout uses a declared fallback and records the outcome. Replay pins plugin bytes/hashes, accepted results, and runtime version as needed.

Runtime selection remains open. Evaluate an interpreter for mobile/visionOS portability and a native runtime for servers; do not assume JIT availability or cross-runtime determinism. SpacetimeDB modules being WASM does not establish nested WASM execution. If necessary, execute plugins in a separate authority/worker and validate returned commands, or admit generated declarative behavior into the module. Client presentation plugins and authoritative rule plugins have distinct capabilities. Downloaded executable code needs platform-specific distribution review.

## 11. Device matrix and technical evidence

Research snapshot: 2026-12-10. Engine/runtime support is evidence for feasibility, not a completed game port. Select and pin an exact Godot/gdext/toolchain/vendor-plugin tuple during implementation.

| Priority | Target | Integration plan | Proof required |
| --- | --- | --- | --- |
| 1 | Quest 3 | Godot Android OpenXR + vendor extensions | gdext package, hands, passthrough, surface stability, suspend/resume |
| 1 | XREAL Aura / Android XR | Godot Android XR/OpenXR | device-specific joints/planes/anchors, rendering and thermal performance |
| 2 | Steam Frame | Evaluate native Linux ARM64 and tethered PCVR | choose supported mode; input/tracking/scene capability audit |
| 2 | Tethered display glasses | Host application plus capability-based display/input | exact model/runtime; tracked spatial or limited display mode |
| 3 | Apple Vision Pro | Godot visionOS immersive integration | gdext toolchain, joint input, placement, plugin runtime/distribution |

Godot reports Android XR and Steam Frame support; see [March XR update](https://godotengine.org/article/godot-xr-update-mar-2026/). Google documents [Aura and Android XR tooling](https://developer.android.com/blog/posts/build-android-xr-devices-tools) and [OpenXR capabilities](https://developer.android.com/develop/xr/openxr). Godot documents Vision Pro immersive rendering and hand input starting with 4.8; see [Vision Pro announcement](https://godotengine.org/article/godot-apple-vision-pro/) and [export guide](https://docs.godotengine.org/en/latest/tutorials/export/exporting_for_visionos.html). These do not establish our gdext compatibility.

Additional implementation references: [gdext](https://github.com/godot-rust/gdext), [Rapier determinism requirements](https://rapier.rs/docs/user_guides/rust/determinism/), [glam](https://docs.rs/glam/latest/glam/), [SpacetimeDB architecture](https://spacetimedb.com/docs/intro/key-architecture/), [reducers](https://spacetimedb.com/docs/functions/reducers/), [Rust SDK](https://spacetimedb.com/docs/clients/rust/), [Jev typed decisions](https://docs.typesafe.ai/introduction), [Apple distribution guidelines](https://developer.apple.com/app-store/review/guidelines/).

The owner currently has an older Oculus device, exact model unknown. Quest 3 is the proposed first new test device; Aura should validate the glasses path within the first target tier. Do not assume older hardware exposes required tracking. No purchase has been made or authorized through this project.

## 12. Verification, performance, and privacy

Require headless fixtures for valid/invalid constructions, closure, bind relationships, local damage, breaches, repair, chalk exhaustion, and malformed strokes. Add properties for translation/rotation invariance within numeric tolerances and explicit scale behavior. Metamorphic tests must not erase intended size-dependent rules.

Replay tests cover stable input ordering, recorded model results, snapshot restoration, schema/rules versions, and interrupted sessions. Rapier's default determinism is local; cross-target behavior needs documented feature settings, stable initialization/order, controlled math, and ARM64/x86/WASM fixtures. Do not promise bit-identical results from using a fixed timestep alone. Server authority plus snapshots/reconciliation remains the multiplayer baseline.

Backend integration checks must exercise duplicate delivery, reconnect, authorization, double-spend prevention, stale AI results, and event/projection atomicity. Plugin tests cover forbidden imports, excessive execution, malformed output, traps, and fallback behavior.

Hardware tests measure static fingertip noise, moving-stroke error, dropout frequency, end-to-end latency, anchor drift, readability, and comfort across representative lighting/surfaces. Record device/runtime versions. Proposed targets: stable native XR frame cadence, local visible stroke update within one rendered frame after input receipt, and no unexplained joins across tracking loss. Establish numeric drawing tolerances from measurements before using them to score skill. Profile thermal behavior and crowded chalkling scenes.

Retain local normalized pose samples only as needed; uploaded diagnostic traces require explicit collection controls. Raw camera footage, room meshes, precise location, and voice are sensitive and are not default model context. Keep world/arena identifiers separate from precise location. Define retention, deletion, reporting/blocking, and generated-content review before public multiplayer. Test telemetry must not expose credentials or other players' private histories.

## 13. Delivery milestones and exit criteria

1. **Architecture and hardware spike:** minimal Rust workspace and Godot scene; desktop pose replay and target-device gdext export; tracked fingertip draws on a stable plane. Record coordinate, capability, latency, and dropout findings. Engine choice is settled, but failed support paths require adapter investigation.
2. **Geometry combat laboratory:** validated circle analysis, visible local resistance/damage, repairs, chalk consumption, waves, one chalkling, and deterministic scripted opponent. Exit when replay explains a localized breach and supplies cannot be duplicated.
3. **Persistent AI rival vertical slice:** one rival, live model dialogue and meaningful tactical decisions, durable history, rematches, progression, offline/failure fallback. Add learned-model planning experiments with explicit baselines; full generative combat intelligence is iterative research, not an assumed capability.
4. **Remote authority and co-located PvP:** benchmark/adopt or replace SpacetimeDB; two target devices share aligned arena state, reconnect correctly, and resolve hits/resources consistently. Rules and artifacts pinned for the match.
5. **Cooperative expedition:** preparation/crafting, one wild encounter with readable counters, shared construction, safe-area recovery, and bounded afflictions. Validate resource economy and defeat behavior.
6. **Generative extension workshop and wider targets:** user/model plugins, evaluated discoveries, richer world/map, Steam/display-glasses coverage, then Vision Pro coverage. Expand earlier if platform findings warrant it without blocking the first tier.

## 14. Open decisions and change discipline

- Exact source constructions, wave semantics, geometric strength functions, and canonical size effects.
- Surface engagement gesture, default scale, erasure, assistance and competitive classification.
- Chalk recipes, costs, buffs/tradeoffs, depletion/refunds, carrying limits, and crafting.
- Duel win conditions versus expedition HP damage and defeat/recovery policy.
- Permanent afflictions and their consent, reversibility, and multiplayer treatment.
- SpacetimeDB adoption, sharding, authoritative tick/subscription rates, and history archival.
- WASM runtime/API, nested-runtime feasibility, and allowed plugin activation boundaries.
- Godot/gdext versions and per-device capability baselines.
- Models/providers, inference hosting, budget thresholds, and learned-world-model training strategy.
- Geographic world scope, phone companion scope, distribution rights, and business model.

Resolve routine implementation choices autonomously within the decided boundaries. Record consequential choices here with rationale and evidence. Do not present proposed values, research results, platform support, or gameplay content as implemented until verified.

Implementation evidence: the first nine-context live generation/review run preserved durable approval-only presentation, but two approved replies mixed human and rival arcs. Focused reviewer retrieval also failed its corpus test. Local-file MLX/GGUF benchmarking is available; neither semantic correctness nor a model promotion is established. See [reviewed dialogue](docs/REVIEWED_DIALOGUE.md).

Proposed semantic review alternative: four independent typed judgments over the same proposal/context, with an explicit versioned abstention policy and full probabilities preserved in accepted history. The core verifies composition; semantic calibration remains an external evaluation. See [atomic review experiment](docs/ATOMIC_REVIEW.md). This does not settle a provider or change combat rules.

Shared-core validation now includes a locked, offline native/Node-WASM replay probe over original stroke fixtures. It compares accepted commands, events, resources and serialized state; findings remain scoped to the measured inputs and runtimes. See [WASM replay evidence](docs/WASM_REPLAY.md). The separate [SpacetimeDB feasibility evaluation](docs/SPACETIMEDB_FEASIBILITY.md) now verifies a pinned local module/client fixture; remote authority remains unadopted.

Opt-in dialogue v10/review-v4 makes Sera-to-human speech ownership explicit in core-owned provider context. This is an unverified prompt experiment; authored paired diagnostics supplement the original regression corpus and do not establish held-out quality. Native defaults stay pinned. See [reviewed dialogue](docs/REVIEWED_DIALOGUE.md#explicit-speech-perspective-experiment).

Android packaging now has separate ordinary-window and generic OpenXR experimental presets, a pinned-template exporter and ARM64/16KiB package checks. This does not establish Quest/Aura runtime support; Android XR still needs the specified vendor/Gradle/min-SDK integration and physical spatial-UI/device evidence. The separate desktop model-worker transport is not implemented on Android. See [export scope and blockers](docs/ANDROID_EXPORT.md).

The sera-v5 tactical observation exposes counts and a weak arc, not full visible positions. A paired held-scout diagnostic shows identical model inputs with different interception outcomes. Position-dependent planning needs a new versioned spatial observation, rather than scoring this ambiguity as a model error. A five-request tactical benchmark is prepared offline; additional paid evaluation remains unapproved. See [tactical evaluation scope](docs/JEV_TACTICAL_EVALUATION.md).

Opt-in sera-v11 tactical jobs include logical-slate circle arcs, current scout bodies and initial legal-action paths. Historical/default jobs omit this additive field. Exact supplies, room/location data and future orders remain private. Snapshots are as of the observation tick; the authority recomputes targeting when a choice executes. Spatial observations fix the measured count-only ambiguity without proving model reasoning quality or changing the default. See [spatial tactic contract](docs/SPATIAL_TACTICS.md).

Local Bonsai spatial-tactic trials failed availability/latency checks: the initial run was queue-confounded and the corrected run stopped on unavailable idle monitoring. No validated v11 choice or positional-quality result was obtained. Defer this local configuration for realtime tactics; compact observations and fast-provider evaluation remain open. See [retained local experiment](docs/LOCAL_SPATIAL_TACTICS.md).

Android XR has a separate Gradle export experiment with pinned OpenXR Vendors5.2.1 AndroidXR staging, minimum API34, Mobile renderer and explicit hand-permission/manifest checks. The AndroidXR AAR and host exporter are staged outside the source tree with no other vendor AARs/loaders. This does not establish native runtime support, physical anchors or Android model-worker transport. See [Android XR packaging](docs/ANDROID_XR_EXPORT.md).

An ADB-only development transport now scopes Android AI spool deliveries by save stream and exact request hash. Backend metadata/envelopes are outside core/domain history; existing authoritative result validation and budgets remain in force. The host bridge never starts providers or copies credentials, and no client network permission is added. This is a debugging path, not the untethered Android backend or hardware/model-quality completion. See [Android AI bridge](docs/ANDROID_AI_BRIDGE.md).

The native dialogue client uses a provisional 120-second monotonic session deadline across generation/review/revision and an explicit cancel control, issuing existing authoritative expiry commands. Reopen grants recovered jobs a fresh session wait; deterministic core history contains expiry outcomes, not wall-clock reads. See [client outage recovery](docs/REVIEWED_DIALOGUE.md#client-outage-recovery). Model semantic quality remains unproven.

Quest3/3S has a separate manifest-only debug packaging experiment using existing Godot OpenXR support. It adds no Meta SDK dependency and is not a substitute for measured headset/hand/permission/lifecycle tests. See [Quest export scope](docs/QUEST_EXPORT.md).

An isolated [synthetic desktop walkthrough](docs/DESKTOP_WALKTHROUGH.md) presents the current draw/repair/breach/study/rematch loop through the existing fingertip command path. Its scripted rival and offline frame timing do not satisfy headset, live-model or restart gates.

Research implementation: the [bounded combat prediction benchmark](docs/WORLD_MODEL_EVALUATION.md) defines proposed visible physical features and replayable action-conditioned transitions. It compares historical typed selections, the scripted policy and simulator branches; optional rules-prompted local LLM prediction is explicitly distinct from a game-trained world model. Production learned prediction remains deferred pending held-out error, counterplay and latency evidence.

The publisher-preview [construction audit](docs/DEMO_RULES.md#construction-illustration-audit) verifies Basic Easton's nine satellite circles and irregular internal nonagon with three omitted sides. Instructional guide lines are not combat strokes. Exact bind-point placement and numerical support remain unresolved; the current diameter-brace adaptation is not promoted to a canonical defense.

The Jev diagnostic uses an [offline preflight and bounded execution helper](docs/ATOMIC_REVIEW.md#bounded-execution-preflight): exact frozen requests, durable single-use allowance and one physical attempt per case. The provider client disables implicit protocol retries so transport attempts require reservations. The subsequently authorized25-request perspective run returned100 valid judgments: primary supported coverage0/12, frozen shadow coverage3/12, with neither accepting an unsupported example. Both gates fail; no semantic-quality pass or policy promotion is established. See [measured evidence](docs/ATOMIC_REVIEW.md#authorized-explicit-perspective-jev-measurement).

The owner-authorized SpacetimeDB2.18.0 native runtime has been acquired and its published archive checksum and executable versions checked. The subsequent local evaluation below supplies bounded module/SDK, transaction, subscription, authorization and graceful restart evidence; it does not establish production readiness. See [acquisition scope](docs/WASM_REPLAY.md#spacetimedb-boundary).

SpacetimeDB 2.18.0 evaluation decision (#13): **defer adoption for the first playable demo**, retaining the local event-sourced authority. Actual shared-core WASM compilation, charged chunk transactions/rollback, owner-filtered SDK subscriptions, duplicate prevention, explicit native domain replay and graceful restart/reconnect passed in a bounded macOS ARM64 loopback fixture. Full JSON defense projections cost 23,352 BSATN bytes per new row in that fixture; this is not wire bandwidth. Compact replication, load/crash/remote tests, retention and production licensing/cost checks precede a PvP adoption decision. Nested WASM execution remains unproven; keep generated plugin execution outside the database. See [evidence and next steps](docs/SPACETIMEDB_FEASIBILITY.md).

A [short-output local review diagnostic](docs/LOCAL_BOOLEAN_REVIEW.md) tested four boolean judgments against the same nine frozen v4 source/proposal messages. The clean local Bonsai run matched 6/9 labels with three false accepts, including the known scout/wave error. Removing prose output did not resolve this regression; no reviewer/default promotion is justified. This is development evidence, not held-out quality or a causal prompt-length comparison.

Opt-in sera-v12 [compact spatial context](docs/COMPACT_SPATIAL_TACTICS.md) uses worker-side lossless table serialization of the same v11 typed observation. All 48 arcs, visible scout bodies, candidate paths and accepted facts remain; no core geometry or combat rules change. Four prepared provider bodies are about 36–45% smaller. The clean local v12 attempt sent one of at most four requests, timed out, then stopped after idle monitoring failed; there is no completed decision or quality evidence. Native scheduling remains v5 until actual participation, latency and action-quality evidence warrants another decision.

New HTTP worker results record an explicit configured `provider_id` beside model/prompt/hash/usage metadata. Provider labels are bounded logical service identifiers supplied outside model responses; URLs and credentials are not provenance labels. Legacy outcomes keep an absent identifier and replay unchanged. New spool executions refuse anonymous results. Provider IDs do not grant gameplay authority or establish model truth. See the [issue #11 contract audit](docs/AI_JOB_CONTRACT.md) for deadline, cancellation, durability, budget and live-evidence scope.

Issue #71 extends provider research to [SubQ Snap and Savant](docs/SUBQ_EVALUATION.md): typed decision/review diagnostics, accepted synthetic dialogue chains and compact-versus-public-history memory probes. This bounded assessment pins model/transport versions and budgets separately from core semantics. No production provider/default or semantic-quality decision is implied by API compatibility or context capacity.

The completed61-attempt SubQ assessment matches all25 frozen Snap review labels and demonstrates actual tactical variation and9 accepted/replayed Savant dialogue chains. A new unsupported brace-support assertion still passed review, and two memory replies confuse player-owned progression under an ambiguous observation schema. Snap remains a tactical candidate; semantic/default promotion and Savant native rollout are deferred. Structured memory correctness does not prove prose continuity or4M-token retrieval. See [results and decisions](docs/SUBQ_EVALUATION.md#results-and-decision).

Opt-in sera-v13/review-v5 carries typed construction-support and Player-owned progression evidence through review, revision and approved source snapshots. Player Study does not establish Rival learning; unknown Rival progression remains unknown. Historical prompt bytes and native v8 defaults remain pinned. See [dialogue evidence](docs/DIALOGUE_EVIDENCE.md).

The authorized fresh v13/v5 evidence evaluation completes46 calls with nine approved/replayed chains. Independent prose inspection still finds an approved two-arc support error and a false compact-memory learning link; long-history retrieval fails both probes. Keep native/default promotion deferred despite absent wrong-owner learning in completed replies. See [fresh evidence decision](docs/DIALOGUE_EVIDENCE.md#actual-result-and-decision).

Opt-in sera-v14/review-v6 adds exact future training-brace footprint evidence, preserving current-support and historical-version semantics. A pure accepted-event reducer computes bounded campaign memory, including separate conceded/breached outcomes and sourced Player learning; models narrate these facts instead of returning replacement counts. Local authority exposes this query over full immutable history. The experimental v15 native path consumes this query; fresh semantic evaluation remains separate. See [grounded rival memory](docs/GROUNDED_RIVAL_MEMORY.md).

The experimental native `--campaign-dialogue` path uses a System `QueueCampaignDialogue` command with an authority-verified complete-history summary. New v15/review-v7 jobs pin it across generation/review/revision and accepted sources; reopen/full audit verify the canonical journal prefix. Core checks current-state/bounds while the backend verifies historical evidence. An explicit, nondefault Snap/Savant worker profile preserves credentials outside clients and uses bounded provider-compatible transport. Native integration is proven with synthetic responses, not live semantic quality. See [native campaign dialogue](docs/NATIVE_CAMPAIGN_DIALOGUE.md).

Desktop release preparation adds a local Apple Silicon app/worker package with isolated saves, pinned official template derivation, ad-hoc signing and extracted-app native/restore/rendered checks. It uses the debug Godot runtime to retain development assertions with optimized Rust; no public release, notarization or model calls are implied. See [Mac package evidence](docs/MACOS_EXPORT.md). Quest/Aura and semantic-quality gates remain required.

The hardware-free [native HTTP session](docs/NATIVE_PROVIDER_SESSION.md) exercises the ordinary Godot scene scheduler and separate worker with synthetic loopback generation/review/tactics, isolated saves, accepted-breach Study/rematch and exact fresh-process restore. Fixture-driven finish advances are separate from timed tactical windows. This adds integration evidence, not live model quality or hardware validation; no hosted mode or default promotion is introduced.

The [native rival assessment preparation](docs/NATIVE_RIVAL_ASSESSMENT.md) pins a private scene/worker project and verifies dynamic requests through a recording relay. A separately approved run is bounded to 24 physical SubQ requests, no hosted retries/warmups and a durable one-use allowance; source/model/transport failures stop it. Withheld dialogue and timing fallback remain observed results, never converted into a semantic pass. This adds no hosted execution authorization or native default change.

The owner-approved [native hosted assessment](docs/NATIVE_RIVAL_ASSESSMENT.md#actual-result-and-decision) completes 12 calls from clean merged 67bbd10: four first-pass approved dialogue checkpoints, accepted source-specific breach/Study recall and four on-time round→saw actions across the braced rematch. Fresh-process restoration, full replay and worker-stop cancellation pass. All unused slots are closed. Preserve the experimental/default boundary: four inspected lines do not establish held-out semantic reliability, richer character development, rendered usability or Quest/Aura hardware acceptance.
