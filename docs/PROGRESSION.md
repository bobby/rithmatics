# Apprentice progression

The first progression reward is **diameter bracing**, an existing demo adaptation. It does not introduce a new canonical construction, a damage multiplier or a second magic resource. Bracing still requires a freehand straight diameter and consumes ordinary chalk.

## Player flow

New native saves enroll in apprenticeship through an accepted `BeginApprenticeship` command. Circle, repair, waves, scouts and erasure remain available; diameter bracing is locked. Finish a duel by causing or suffering an actual circle breach, then press **Study duel N's breach**. Winning is not required. Concession does not create a lesson.

Studying unlocks diameter bracing permanently for that save. The learned-technique button shows its source duel and breached arc. Rematch preserves both learned techniques and an unclaimed qualifying lesson. The player may study an earlier recorded breach during a later preparation phase; the explicit source encounter must match the available lesson. New qualifying breaches replace an older unclaimed lesson. There is one technique in this first slice, not a completed progression tree.

Existing saves remain unrestricted and replay unchanged. They may explicitly enroll using **Start apprenticeship** during empty preparation; rematch first if a circle or scouts are present. Enrollment is not available during combat or an active stroke. Earlier legacy duels do not retroactively earn a lesson. Reopening an empty native save enrolls it once; reopening an existing history does not reinterpret its rules.

## Authoritative contract

- Optional `State.apprenticeship` defaults to absent and is omitted in legacy serialization. Model observations do not acquire progression/inventory data, and existing provider request bodies remain unchanged.
- `ApprenticeshipStarted` creates the novice state. An accepted `EncounterEnded` projects a `BreachLesson { encounter, player_won, breached_arc }` only when the player is enrolled and has not learned the technique. Concession never creates that fact.
- Player-only `StudyBreach { encounter }`, outside combat and active drawing, validates the recorded source and emits `TechniqueLearned { technique: DiameterBracing, source }` plus feedback. Model dialogue is not a reward proposal and cannot mutate this state.
- A repeated claim for the learned source produces no new events or inventory effects. Wrong-source claims reject. Backend command-ID receipts also deduplicate retries, including after checkpoints/restart.
- Both whole-stroke and streamed brace commands check the unlock before depositing or charging chalk. Once unlocked, they use the original geometric validity and cost rules.
- Reward events, updated progression and the command receipt commit in the same local-authority transaction. A failed pre-commit write leaves the lesson unclaimed; an uncertain commit follows the existing recovery-required policy.

The new commands/events are an additive domain-v2 extension; older executables cannot read histories containing them. Storage format 3 remains unchanged. Accepted outcomes plus the enrollment flag determine progression during full command replay; no provider or wall clock is consulted.

## Verification and limits

Core fixtures cause real local breaches through validated waves/rival attacks for both wins and losses. They check locked whole/streamed attempts, no-charge rejection, actual post-unlock support/cost, concessions, fabricated dialogue rewards, actor/phase/source guards, pending strokes, rematches and legacy serialization. Local-authority coverage checks checkpointed eligibility, failed reward persistence, retry/deduplication and full replay.

The strict native smoke uses a temporary save supplied by `tools/smoke.py`. It checks automatic fresh-save enrollment, locked-tool UI, a real breach, study-button unlock, paid bracing on rematch and reopening the learned save. Direct `--smoke` without a temporary-save argument exercises the same progression in memory. Pose/capture laboratories remain unrestricted isolated fixtures unless explicitly enrolled.

No live model call is necessary to grant or replay a technique. Existing freeform model lessons still need semantic validation and may recommend an unavailable technique or an unsupported interaction; their text cannot override unlock or combat validation. Advanced construction unlocks, recipes, character progression and physical-device usability remain future work.
