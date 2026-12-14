# Demo ruleset: demo-adaptation-v2

Implementation ledger for [DESIGN.md](../DESIGN.md), not a claim that these numerical rules appear in the novel. The current laboratory is an implementation foundation, not the completed milestone.

## Default learning mode

Ordinary launch now uses [turn-based training v1](TRAINING_LIFECYCLE.md): safe green practice, timed amber preparation, red player/rival turns and finite resolution windows. One successful action per untimed player turn; 120 simulation ticks per actor resolution; 90–600 anticipation ticks for Sera. All are gameplay adaptations. Geometry, local damage, chalk and earned Study rules below are shared; their original real-time timing remains available with `--legacy-realtime`. New histories preserve old command decisions/request bytes rather than reinterpreting them. Onboarding graduation into slow real-time and wild encounters is deferred.

## Provenance

Authoritative diagram reference: the owner-downloaded [local original JPGs](DIAGRAM_REFERENCES.md), especially [two-/four-point circles](the-rithmatist-interior-art_files/298px-Rithmatist_-_Circles.jpg), [advanced bind points](the-rithmatist-interior-art_files/298px-Rithmatist_-_Advanced_Bind_Points.jpg) and [chalkling binding](the-rithmatist-interior-art_files/298px-Binding_Chalklings.jpg). Open the images directly; do not use the saved HTML or depend on remote gallery access. Inspected source concepts remain distinct from gameplay tolerances and formulas.

| ID | Rule | Classification / evidence |
| --- | --- | --- |
| warding-circle | A drawn warding circle provides defense; drawing quality matters | Source concept: [author's book introduction](https://www.brandonsanderson.com/pages/standalones-non-cosmere), introductory description of Lilly drawing a warding circle |
| vigor-offense | Lines of Vigor attack an opponent's circle | Source concept: [publisher's chapter-one excerpt](https://us.macmillan.com/books/9781427221148/therithmatist/) |
| activation-surface | Completed figures animate but remain two-dimensional on the drawing surface | Source concept: [author's launch description](https://www.brandonsanderson.com/blogs/blog/the-rithmatist-out-now); timing/contact thresholds remain adaptations |
| vigor-making | Waves damage chalklings; chalklings can intercept waves | Source concept: publisher chapter 1, Fitch/Nalizar duel; hitboxes, HP and cooldowns remain adaptations |
| circle-binding | Chalklings may be bound to circles | Source concept: publisher chapter 1; our diameter-endpoint binding scheme is not established by that passage |
| easton-concept | Easton uses nine satellite circles and internal bind-point lines forming an irregular nonagon | Source concept: publisher chapter 1 lecture; precise coordinates and stability formulas remain unverified |
| local-resistance | A circle has 48 angular arcs with local quality, material, support, and damage | Gameplay adaptation; no canonical formula claimed |
| diameter-brace | Straight opposite-edge diameter supports three arcs at each endpoint, at most four support points per arc | Provisional gameplay adaptation; not a verified canonical construction or binding scheme |
| wave-profiles | Round and saw tools launch 3- and 4-damage packets with 30/42-tick travel | Gameplay adaptation: validate round/saw profiles before activation; the source reflection concept is verified in the local diagrams but unimplemented, while the exact canonical round/saw distinction remains unverified |
| rival-counterplay-v1 | Explicit new training starts pin quick round probes, slow/heavy saw pressure and moving scouts; every rival action costs 600 chalk | Gameplay adaptation, disclosed before combat; historical starts retain the original round-wave pressure mapping. See [profile contract](RIVAL_COUNTERPLAY.md) |
| apprentice-bracing | New saves unlock diameter bracing by studying an accepted breach, win or loss; concession does not qualify | Gameplay adaptation; explicit enrollment preserves old unrestricted histories. No bonus to geometry or free chalk. See [progression contract](PROGRESSION.md) |
| making-scout | A validated closed footprint creates a 3 HP scout, moving at 0.35 m/s and biting one arc for 1.5 damage every 60 ticks | Gameplay adaptation; this is an entity with a route and attack timer, not a wave projectile |
| scout-binding | Draw near a diameter endpoint to bind a guard; Attack releases it, Hold stops it | Gameplay adaptation, not a verified canonical bind-point construction |
| source-binding-v1 | Opt-in two-/four-/six-point layouts use implicit guide geometry and paid scout tethers; the first accepted tether fixes rotation | Source relationships verified in local diagrams; numerical recognition bands, one guard/point and owner-based combat remain adaptations. See [binding contract](SOURCE_BINDINGS.md) |
| tether-junction-v1 | An off-point tether contact halves local capacity; repeated contact does not compound it, and repair preserves the flaw | Source weakening concept; the factor, arc discretization and activation-at-completion timing are explicit adaptations |
| scout-contact | Guards intercept enemy waves; opposing scouts exchange 1-damage contact attacks every 30 ticks | Gameplay adaptation; fixed 60 Hz checks and swept sphere queries define collisions |
| duel-breach | One fully depleted arc ends a training duel | Breach victory is a source concept in publisher chapter 1. The depleted-arc cutoff and gap width (radius × TAU / 48) are gameplay adaptations; multi-arc thresholds require future rules versions |
| chalk-budget | Each meter of accepted stroke costs 1,000 inventory units; training defaults to 20,000, with optional pre-drawing ordinary-chalk presets of 10,000 or 5,000 retained across refill/rematch | Gameplay adaptation. No separate mana/manna pool |

The evidence above and the local diagram audit verify source concepts, including two-/four-/six-point layout relationships and Forbiddance reflection. Numerical recognition tolerances, diameter-strength bonuses, size effects and exact round/saw semantics are not established by those diagrams. All current simulation/recognition constants remain game rules.

Source audit (2026-12-11): the publisher chapter-one excerpt linked above and author launch description were inspected directly. These broad source concepts do not establish the current recognizer formulas or a canonical complex-defense fixture. At that audit, the introductory circle plus diameter-brace adaptation was the implemented subset; the later source-binding implementation is recorded below. No book diagrams or substantial passages are reproduced, and the documentation audit itself changed no gameplay/history/model contracts.

### Construction illustration audit

The [Spanish publisher preview](https://www.penguinlibros.com/ar/ciencia-ficcion/313545-libro-el-rithmatista-9788466655866/fragmento), translated by Albert Solé, links the original illustrated [Basic Easton construction](https://fragmentos.megustaleer.com/MES-091201/Images/1_defensaeastonbasica_fmt.jpeg). Inspected on 2026-12-11: nine satellite circles attach at bind points; the irregular internal nonagon omits three sides. Some guide lines shown are instructional and are not drawn in use. The polygon trades movement space for stability/protection; some variants bind defensive chalklings to the outer circles. These are source concepts, not numerical support/damage formulas.

The inspected JPEG has SHA-256 `9458f8773aa34996aa1c2ccbe4b4333938aa4137786cd745ca84c591e0abc4e6`. It remains outside the repository; no diagram, tracing or transcription is included. This identifies the viewed edition/image without treating an illustration as a coordinate dataset. Do not implement all visible guide lines as physical reinforcement or treat nine evenly spaced points as verified Easton geometry.

The author [announces the illustration gallery](https://www.brandonsanderson.com/blogs/blog/the-rithmatist-illustrations-book-expo-america-updates) and [links a five-chapter excerpt](https://www.brandonsanderson.com/blogs/blog/the-rithmatist-excerpt). Current gallery-widget/excerpt access failed in this environment. A [German preview indexed as 42 pages](https://www.lesejury.de/media/samples/866/9783453269866_leseprobe.pdf) has readable cached text naming two-/four-point circles and warning about misplaced attachments, but its live URL redirects to a site-closure page. Its bind-point diagrams could not be visually verified. A current retailer-linked German EPUB sample stops before those diagrams. Neither cached text nor a fan redraw establishes exact positions.

That earlier publisher audit supplied Easton topology evidence only. The owner subsequently provided local JPGs: the [two-/four-point diagram](the-rithmatist-interior-art_files/298px-Rithmatist_-_Circles.jpg) and [advanced notes](the-rithmatist-interior-art_files/298px-Rithmatist_-_Advanced_Bind_Points.jpg) are now directly inspected. Opposite/quarter-turn bind points and freely rotated layouts are source-backed; their dots and diameters are guides rather than drawn reinforcement. Off-bind attachments weaken junctions. Six-point hexagon placement, triangle-derived nonuniform nine-point placement and wave/reflection concepts were also inspected; see the [file-by-file audit](DIAGRAM_REFERENCES.md). The [selected two-/four-/six-point implementation](SOURCE_BINDINGS.md) now supplies legal tether geometry and explicit numerical junction adaptations. Nine-point/satellite geometry remains outside that subset. Physical diameter support and endpoint auto-binding stay separate training adaptations; historical rules are unchanged.

## Recognition and integrity

Circle recognition requires at least 12 points, at least 0.4 m of path, finite coordinates within ±4 m, fitted radius 0.08–1.25 m, a closure gap no greater than `max(radius × 0.12, 0.012 m)`, and one full turn without excessive reversals. The laboratory additionally requires the player's circle within 0.3 m of the near marker and radius at most 0.6 m.

New native input uses `CircleSimpleV1`, which additionally rejects boundary crossings, nonadjacent touches/overlaps and retracing using the deposited polyline. Identical repeated samples and numerical endpoint closure are handled without changing the fit or quality. Legacy `Circle` strokes retain their older recognition behavior. This is a gameplay adaptation; see [topology and compatibility](SIMPLE_BOUNDARY.md).

Arc quality derives from deviation from an algebraically fitted circle, after resampling by path length to avoid rewarding or penalizing tracking sample density. Current local capacity is `(3 + 9 × quality) × material + support`. Remaining resistance is `max(0, capacity − damage)`. Impacts affect one local arc. Retracing in repair mode adds material (capped at three coats), retaining prior damage. No scalar circle HP replaces these arcs. This formula does not yet model canonical radius-dependent strength.

Invalid completed drawings still deposit and consume chalk but produce no new magical defense. Technical invalid requests (nonfinite coordinates, oversized payloads) are rejected before spending. Cancellation does not refund accepted marks. An exhausted stroke is truncated and visible, with no newly activated magic. The last deposited mark remains visible for inspection even if recognition failed; active constructions render above it. Live input deposits ordered chunks of at most 64 new points during contact (normally every 50 ms). Each chunk atomically records its points and incremental chalk spending. Cumulative length is rounded per segment to integer nanometers and charged in whole millimeters with fractional carry across chunks; splitting the same polyline changes neither total price nor geometry. A stroke is limited to 4,096 points. Completion activates valid geometry; exhaustion or a point limit closes the mark without activation. Rejected chunks charge nothing and preserve prior accepted deposition. Esc/cancellation, tracking discontinuity, focus loss, pause and encounter completion retain paid marks without activating them. Ordinary contact lift completes the stroke. Restarted clients cancel recovered contact before accepting new drawing. The whole-stroke command remains for historical replay and fixtures; its original arithmetic/events are unchanged.

Erasure removes the player defense during preparation and converts its bound guards to held scouts. Local erasure, advanced topology and canonical binding constructions remain open. Waves use validated drawn profiles and endpoint direction with circle intersection; this is not a completed optical wave/reflection model. Rival targets are restricted to circle arcs facing the attacker, rather than phasing through the front to strike the back.

## Offensive recognition and scout behavior

Wave strokes must progress forward at least 0.12 m, contain at least eight usable samples, and alternate between crests/troughs with amplitude 0.005–0.15 m. Resampling along the travel axis removes tracking-speed bias. Round curves have continuously varying slope; angular saw profiles have nearly constant slope between corners. A slope-flatness threshold of 0.82 separates them in this adaptation. Wrong-profile/straight/invalid drawings consume deposited chalk but do not launch attacks. Thresholds need real finger-tracking playtests. World rotation and uneven sample density are covered by headless fixtures.

A scout outline is a small simple closed polygon (at least four corners, radius 0.02–0.15 m, no nonadjacent edge intersections). Its original local outline is retained, with a circumscribed sphere as its declared collision footprint. Art cannot change that radius or the scout's strength. At most six scouts per actor can be active. Their creation consumes actual stroke material; commands consume no additional chalk.

An outline within 0.075 m of an unoccupied brace endpoint binds outside that endpoint as a guard. Other nearby outlines start an attack route. Friendly circles permit passage in this adaptation. Guards and held scouts stay still; Attack issues a route from their current position and Hold freezes their current position. Routes use absolute logical ticks so movement does not accumulate per-frame integration drift. Scouts bite their chosen arc on arrival and then once per second. Opposing bodies fight on contact; that shared attack cooldown takes precedence over biting a circle while engaged.

Waves can hit a moving enemy scout before reaching a circle. Relative swept motion, evaluated at the fixed 60 Hz timebase with Rapier sphere queries, prevents fast waves from tunneling between ticks. A destroyed scout is removed by a recorded event. A guard protects its physical location, not the entire circle; a rational rival may choose a different exposed arc. Headless scenarios first damage an arc and then brace/guard it to demonstrate genuine interception and contact defense.

These are reviewed gameplay adaptations in development, not claims of canonical creature behavior. Full Forbiddance interactions, wave reflection, richer commands and generated chalkling forms remain future work.

## State and replay

One local authority accepts actor-scoped commands and appends event batches transactionally. A per-encounter logical clock advances in batches at a 60 Hz timebase. Arrival order and projectile ID break impact ties. No global wall clock, provider call or Godot object enters the core.

OS-held file locks exclude competing writers and release automatically after a process crash. Successful no-op commands also reserve their IDs. The local backend now uses storage format 3: a checksum-protected manifest contains a checkpoint and recent tail, while full prefix history lives in immutable archived segments. Every 128 accepted batches, the checkpoint advances; empty-event command IDs count too. New segment files are synced before manifest replacement, and in-memory projection changes only after commit. A shared 64 MiB limit includes the manifest and all referenced segments. Restart verifies checksums/cursors and re-decides only the tail; explicit full audit re-decides all history. Checksums protect local storage integrity, not authentication of externally supplied snapshots. See [local storage](LOCAL_STORAGE.md). Duplicate command IDs return the original outcome; reused IDs with a different request fail.

The current persistence determinism domain is the pinned native build on this machine. Cross-target replay must be measured before being advertised, even with Rapier enhanced determinism. Separate commands and accepted model results are recorded. The before/after breach view replays accepted events to reconstruct the actual decisive impact without model calls or changes to live state. Concession records a loss without inventing a breached arc, then permits refill/rematch.

The streaming command/event variants and defaulted state fields are additive to v2; older v2 journals still replay without rewriting or migration. Older executables refuse the new command variants. `fixtures/legacy-v2-journal.json`, recorded from commit `46e1dda` before streaming, verifies compatibility. Schema/ruleset v2 uses a separate `demo-history-v2.json` file. Existing v1 journals remain preserved; migration is not implemented and incompatible history is refused rather than silently replayed with different rules.

## Input and fixtures

`fixtures/strokes.json` contains original synthetic examples: a closed circle, a local dent, an open circle, a straight diameter, round/saw wave sketches, and a simple chalkling sketch. They are developer fixtures, not copied book art or canon assertions. Tests also generate translated/rotated and unevenly sampled paths.

Fingertip projection uses a frozen logical plane, 2 cm engagement / 3.5 cm lift bands, a 1.5 mm sample deadband, and a 150 ms stale-sample cutoff. Jumps over 15 cm lift chalk. These are provisional noise-handling constants, not measured skill-scoring tolerances. Dropout/frame changes cannot bridge disconnected strokes. Desktop pointer input bypasses the hand tracker but uses the same authoritative stroke commands.

## Remaining milestone evidence

Track the complete acceptance criteria in [the milestone](https://github.com/bobby/rithmatics/milestone/1). In particular, the current scripted rival is not model-driven; the initial OpenXR hand input is not hardware verified; manual plane placement is not automatic plane detection or shared anchoring. No issue should be closed solely because a development proxy works.

## Versioned local rival inference

New clients pin requests to `sera-v3` with `QueueAiVersioned`. Legacy `QueueAi` stays pinned to `sera-v2`, so changing the default for new work cannot rewrite historical event decisions. Both versions remain supported by the worker. V3 dialogue uses a strict two-field response: an exact sentence chosen from supported observation facts, and a generated lesson of at most 240 characters. The worker rejects a fabricated observation sentence. This is a bounded grounding mechanism, not proof that arbitrary lesson text is semantically correct.

Tactics can use TypeSafe choice probabilities or an explicitly selected chat model with a JSON-schema legal-action enum. Both produce the same validated core command and must meet the same staleness/chalk checks. Local evaluation holds the logical decision tick fixed while inference runs, so acceptance/replay does not by itself prove that a model beats the two-second realtime fallback deadline. See [local evaluation](LOCAL_RIVAL_EVALUATION.md).

## Scheduled tactical turns

`QueueTactic` records the due tick in the job and permits a request within the preceding 180 ticks. Ready results wait in the local spool until that turn is due (or a paused clock resumes); application still validates actor/context, visible geometry, available chalk and legal action. The due tick must still match the current turn. The scheduled context may be at most 300 ticks old, and completion must occur no later than due + 120. A result polled exactly at the deadline is considered before fallback.

The core's pure `next_rival_command` policy and backend `drive_rival` orchestration advance neither time nor provider calls. Clients invoke them after polling results on each simulation batch. Failure/expiry records the failed turn, preventing a new request from resetting the deadline. At due time an explicitly failed turn can fall back immediately; with no result/failure, it falls back at the first poll at or after due + 120. A later turn can request a model again. These are timing/availability rules, not a new attack cadence or strength buff.

Legacy jobs omit `scheduled_tick` and preserve their original due/age checks. `fixtures/ai/pre-scheduling-v3-history.json` records real pre-scheduling outputs from `a9526b0` and verifies complete replay without rewriting. Disabling model tactics cancels pending tactical work; reopening the client in its default disabled mode does the same. Dialogue jobs remain independent.

## Local impact boundary evidence

The [authority fixtures](../crates/state_local/tests/impact_boundaries.rs) aim accepted round-wave sketches at points 2 mm to either side of the rival circle's front arc boundary. Each pair of impacts damages only the selected arc (35 or 36), preserving every other arc and the struck arc's quality, material and support. Each accepted sketch emits one drawing charge; resolving its impact adds none. Checkpoint/reopen and full command re-decision match.

A separate geometric tangent construction places directions 1 milliradian inside/outside tangency against the accepted fitted circle. The inside sketch produces one local impact; the outside sketch is deposited/paid but misses and leaves every defensive arc unchanged. Advance does not charge chalk or repeat the hit. These offsets deliberately avoid floating-point ties; exact tangency and arbitrary cross-target bit identity are not established.

Run `cargo test -p state_local --test impact_boundaries --locked`. These are synthetic logical-slate cases under the existing adaptation, not physical gap/hand-tracking measurements or canonical wave rules.
