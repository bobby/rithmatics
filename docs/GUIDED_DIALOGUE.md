# Guided rival dialogue

Sera's v5 braced lesson implied that a brace directly counters scouts, which the demo does not implement. The earlier failure remains recorded. New native dialogue jobs use **sera-v6** and **demo-lessons-v1** to provide explicit teaching sources while retaining generated character prose. Tactical jobs keep their existing versions and behavior.

## Contract and presentation

The pure core builds a teaching context from accepted state: exact factual sentences and applicable lesson IDs with rule guidance. Facts cover current circles/braces/scouts, visible damage, completed outcomes and current phase. The catalogue distinguishes braces supporting endpoint arcs from guard scouts intercepting attacks. It excludes bracing for an apprentice who has not learned it, guard binding with no free endpoint, extra scouts at the limit, repair without damage, and study/review without an accepted qualifying outcome.

The model chooses one exact observation and one allowed lesson ID, then writes up to 240 characters of fresh dialogue in Sera's voice. The worker parses a strict response object; the core independently checks fact membership, lesson availability, text bounds, prompt kind/profile and current teaching-context equality. A changed construction, outcome, unlock or applicable lesson invalidates the pending response. Clock progress alone does not invalidate it. Advice during paused discussion refers to play after resuming.

Accepted `GuidedDialogue` output records the observation, lesson ID and generated prose. The projection shows Sera's response and a separate **Referenced training rule** derived from the accepted source. The source is attached to the last accepted response, not a claim that its observation remains current forever. Model text does not grant techniques or change combat rules. Source validation does **not** prove that arbitrary prose accurately paraphrases its rule; semantic evaluation remains necessary.

No extra model call or classifier is hidden in this path. One dialogue job still makes one provider request per attempt under the existing worker budgets. Facts/lesson applicability include the training capabilities needed for teaching, not private chalk inventory, credentials, camera/room data or location. Tactical observations do not acquire this teaching payload.

## Compatibility and replay

- Only v6 dialogue jobs receive optional `RivalObservation.dialogue_context`; its absent value is omitted for historical v2–v5 jobs. All 12 recorded prior request bodies remain unchanged.
- V6 is dialogue-only and works with either legacy or counterplay encounters. Old outputs/templates remain supported. A v6 job cannot accept a legacy free-text output or a fabricated lesson ID.
- Optional `State.dialogue_source` defaults to absent. It survives snapshot/full replay and clears when dialogue expires or is replaced by a legacy response. Rematch resets presentation while preserving accepted domain history.
- Changes to the pinned catalogue or v6 contract require a new version with old replay behavior retained. These are demo adaptations, not unverified claims of source-book canon.

## Evaluation

```sh
python3 tools/evaluate_local_rival.py --dialogue-only --output /tmp/rithmatics-guided-dialogue
```

Use an already installed local Ollama model; the existing local-only/no-download checks still apply. This mode runs nine fixed synthetic game contexts: novice, learned technique after a real breach, plain/braced/guarded defenses, local damage, win, loss and concession. Each context is produced by accepted commands, with one model job, a recorded exact request/result, full history audit and checkpoint/restart equality. A warmup is additional; the clock is frozen for discussion. This is not a real-time combat or headset test.

The report marks semantic review pending. Review the generated sentences against both their selected fact and training rule; count invented history, unavailable actions, unsupported interactions and role confusion separately from mechanical contract acceptance. A source-valid but false sentence must not be reported as a semantic success. Live v6 evidence has not yet been recorded.
