# Turn-based training v1

The ordinary demo now uses this explicit gameplay adaptation for #103. It is not book canon or a real-time balance claim. Source geometry, recognition, local resistance, chalk costs and progression remain unchanged. The separately versioned real-time laboratory remains available with `--legacy-realtime`; its histories and measured AI artifacts keep their previous interpretation.

## Player flow

| State | Cues and controls | Authoritative behavior |
| --- | --- | --- |
| Practice | Green, labeled safe drawing; Start duel, Reset practice, supplies, construction tools and inspection | No autonomous attacks or physics. Reset/start clears the board and refills declared training chalk; no outcome/reward. |
| Preparation | Amber, large countdown; construction tools, inspection, Pause, Practice | Default 30 seconds. Select 15/30/60/120 before starting; core permits 5–120 for tuning. Final five seconds pulse, or stay static with Reduce motion. |
| Preparation incomplete | Explicit explanation, retry or practice | At zero, unfinished contact closes without activation/refund. Missing valid defense records no loss. Retry starts fresh supplies and a fresh full countdown. |
| Your turn | Red, persistent actor label; only legal combat tools, End turn/Pass, inspection, Pause, Concede | Untimed decision/drawing; one successful completed action. Invalid/canceled marks retain chalk cost and allow retry. No physics until End turn. |
| Sera's turn | Red, thinking label; inspection, Pause, Concede | No player combat submissions; physics frozen. One rival action, then resolution. |
| Resolution | Red, accepted move/target and damage text; animated waves/scouts, inspection, Pause, Concede | Exactly 120 simulation ticks (2 seconds) after each actor's action/pass. Both actors' existing entities advance. Persistent scouts remain for later windows; never wait for them to become inactive. |
| Outcome | Victory/defeat or concession, Study/review, Rematch, Practice | Earned techniques and rival memory persist. Rematch starts fresh amber preparation; practice records no additional outcome. |

The player acts first after preparation. Completing a recognized repair, brace, tether, wave or scout, or issuing a valid scout order, uses the action. Individual streamed chunks are not actions. Pass is free. Supply exhaustion that never completes valid geometry leaves the action available; the player can pass. Preparation permits construction/scout orders but no waves or infinite refills. Practice refills and board resets use laboratory supplies, not a campaign economy.

Each actor's effects receive the same finite resolution window. Waves resolve within it; scouts can move/bite/intercept during either actor's window. The current parameters are deliberately simple teaching defaults, not proven balance. Resolution feedback derives from accepted damage/destruction events, retains the last eight effects and reports local remaining resistance. Target telegraphs do not claim a hit in advance. Inspection exposes detailed geometry and damage.

## Clocks, interruption and persistence

`TrainingV1` commands and `TrainingChangedV1` events own stage, countdown, turn ID, action budget, thinking time and resolution. The optional state extension is absent from legacy snapshots. The core reads no wall clock. The adapter supplies bounded 60 Hz ticks only during preparation, rival anticipation or resolution. Player drawing/reading time advances neither physics nor cooldowns. Fractional frame time stays outside core; transition overshoot is discarded.

Pause, focus loss, application suspension and XR interruption cancel paid contact and freeze countdown/resolution. Resume is explicit; reacquisition cannot bridge old contact. A frame stall over 0.5 seconds pauses instead of applying catch-up. Ordinary frame time is accumulated without the old real-time 0.25-second clamp. The adapter also cancels recovered contact and pauses any reopened active training session before it can tick. The saved stage/turn/ticks remain intact.

New ordinary saves use `user://training-history-v1.json`, sibling `training-history-v1.ai/` and `training-history-v1.json.history/`. Existing `demo-history-v2` saves remain available with `--legacy-realtime`. No automatic progression/history migration occurs between these separate profiles. Copy the save, history directory and AI spool together. Storage format 3 and domain protocol v2 retain their existing meanings; old executables cannot read the additive training commands. Full `journal_audit` re-decides them without inference.

## Rival contract

`sera-training-tactic-v1` binds the model job to encounter, combat tick, turn ID, legal choices and the CounterplayV1 profile. It discloses one action, frozen decision time and 120-tick resolution. Existing v5/spatial request bodies remain unchanged when the optional turn is absent.

Sera shows at least 90 training ticks (1.5 seconds) of anticipation, including inference wait. An early result stays held; pause also holds it. After 600 ticks (10 seconds), an absent model result expires and the scripted fallback acts once. Explicit unavailability or exhausted call capacity selects the baseline after the same minimum anticipation. Disabling model tactics retires the outstanding request. Late, duplicate, wrong-kind, canceled or previous-turn outputs cannot act or charge chalk. Every accepted rival action costs the existing 600 chalk; exhausted Sera passes. Physics remains frozen during the entire wait.

Ordinary startup still makes no model calls. The optional worker keeps its existing per-spool limits and credentials isolation. Existing experimental guided dialogue remains available after combat; dialogue timing does not drive turn resolution. No hosted quality result is claimed for this new mode. Previous closed inference allowances remain closed.

## Verification and remaining limits

Offline authority tests cover deadline/contact cancellation, exact pause, action/actor gates, paid invalid strokes, finite wave/scout windows, fallback, stale/duplicate outputs, checkpoint/reopen and full re-decision. The native `--training-smoke` exercises real phase controls, normalized fingertip samples and earned Study/rematch; it must emit `RITHMATICS_TRAINING_OK` without script errors. `tools/smoke.py` also retains all legacy smoke and process-restart gates.

For rendered checkpoints, create an empty directory and run:

```sh
mkdir -p build/evaluations/training-frames
# Requires a display/GPU; isolated memory state, no worker or player save.
godot --path godot --xr-mode off -- --training-smoke --training-frames="$PWD/build/evaluations/training-frames"
```

This synthetic walkthrough captures eight checkpoints: practice, final-five preparation, player/rival turns, accepted attack, damage, earned breach and a paid learned rematch. It also checks paused concession, missing-save handling and invalid-input countdown preservation. It does not validate headset reach, readability, tracking or comfort. Actual Quest/Aura tests and hosted turn-mode semantic evaluation remain unrun.

Future onboarding is **turn-based tutorial → controlled slow real-time matches → dangerous exploration and real-time wild chalkling encounters**. Full story progression, gates, wild encounters and real-time tutorial graduation are deferred. AI prose alone must never award completion.
