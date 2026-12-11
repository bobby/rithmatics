# Rival counterplay profiles

The `demo-adaptation-v2` magic primitives remain unchanged. New native-client duels explicitly start with the **CounterplayV1** rival profile. These are gameplay adaptations, not claims of canonical wave behavior.

| Legal choice | LegacyV2 | CounterplayV1 |
| --- | --- | --- |
| ProbeWeakArc | Round wave, 3 damage, 30-tick travel | Same quick round probe |
| PressureBrace | Round wave, 3 damage, 30-tick travel | Saw wave, 4 damage, 42-tick travel |
| SendChalkling | Moving 3 HP scout with repeated local bites | Same scout |

Every choice costs the rival 600 chalk. Both wave types can be intercepted by scouts. Heavy pressure trades greater local damage for more reaction time; it prefers unsupported facing arcs, while the probe selects the weakest facing arc. The old targeting and scout logic are unchanged. There is no hidden inventory access or mid-encounter profile change.

Previously, different selected tactic labels could produce the same round wave at the same target. That was insufficient evidence of meaningful adaptation. The evaluation now records actual launched projectiles/scouts, and `--counterplay` requires the plain/braced rematch to produce different physical effects, not merely different labels.

## Pinning and replay

- Historical `StartDuel` selects the original behavior. Its messages, decisions and events are preserved.
- The new `StartTrainingDuel` command emits `RivalProfilePinned { profile: CounterplayV1 }` immediately before `DuelStarted`. It is player-only, preparation-only, and rejects an unfinished stroke. Repeating it during combat cannot change the profile.
- The profile is part of state, checkpoints and model observations. Missing fields deserialize as `LegacyV2`; legacy values are omitted on serialization so recorded requests retain their original representation.
- New tactical requests use **sera-v5** only for CounterplayV1. Legacy jobs retain sera-v2/v3/v4 templates and validation. Native dialogue now uses the separate reviewed teaching workflow; historical profile-based dialogue remains pinned. See [guided dialogue](GUIDED_DIALOGUE.md).
- A model result for another profile is rejected. Rematch preserves memory and returns to preparation; the next accepted start command pins that encounter's profile again. Loading a legacy in-progress duel keeps its original profile.
- The native help panel discloses the next/pinned profile, damage and travel times. Saw/round projectiles already render different wave glyphs.

Cross-platform replay identity remains unproven. Profile/version extension is not a migration of pre-v2 magic rules, and older executables cannot consume the new commands/events.

## Verification and evaluation

Headless tests compare actual impact timing and per-arc damage, scout interception of both waves, chalk validation, profile/actor/phase guards, profile-bound model completion and checkpoint/full-audit/restart. Worker tests compare all twelve actual recorded v3/v4/v5 request bodies with their original artifacts and verify v4 typed descriptions/grounded dialogue.

For a fresh real-model comparison using an already installed local Ollama model:

```sh
python3 tools/evaluate_local_rival.py --realtime --counterplay --output /tmp/rithmatics-counterplay-eval
```

The existing local-only/no-download/call/time limits still apply. The worker receives the changed construction and accepted rematch memory, selects the tactic, and the authority records its actual effect. The evaluation checks the effect against the pinned contract and requires variation between the two live-model cases. The unavailable-worker case still requires one bounded fallback. Failure evidence is retained; a model that picks the same effect for both patterns fails this comparison rather than being called adaptive.

The clean `820fb65` [v4 evaluation](../fixtures/ai/command-r7b-counterplay-v4.json) failed its variation gate: both actual effects were round waves, despite accepted timely model results and a correct unavailable-worker fallback. V5 adds a recorded last-model-tactic fact derived only from accepted v5 `AiCompleted` events and retained across rematches, plus an explicit teaching/counterplay objective. Old prompts remain pinned. The clean `65f5b09` [v5 evaluation](../fixtures/ai/command-r7b-counterplay-v5.json) passed the physical-variation gate: plain → round (3 damage / 30 ticks), braced → saw (4 / 42). Results were ready at ticks 163/137, before due tick 180, and acted at ticks 184/181 (3.096/3.051 s). Stopping the worker produced one fallback at tick 307 (5.165 s). All three restarts matched. The two factual dialogue slots matched accepted observations, but the braced lesson suggested using a brace against scout moves, an unsupported rule claim. This is one successful tactical comparison, not a broad model-quality or dialogue-semantic pass. Typed Jev/provider contracts do not establish a live Jev run; local chat selection remains explicitly a chat-model alternative. This profile alone does not satisfy all of issue #12: progression, broader semantic evaluation and character continuity still need evidence.
