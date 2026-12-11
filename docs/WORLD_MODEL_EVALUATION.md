# Bounded combat prediction evaluation

Issue [#14](https://github.com/bobby/rithmatics/issues/14) is a research gate. This benchmark measures the current small action space; it is not a production learned world model. Numerical combat rules remain labeled adaptations in [DEMO_RULES.md](DEMO_RULES.md).

## Issue #14 acceptance audit

The bounded research evaluation is complete, with a **defer** decision. Its criteria permit documenting a missing learned artifact and a concrete next experiment; they do not require production model training or a successful language-model proxy.

| Criterion | Evidence in this evaluation |
| --- | --- |
| Small visible-state/action/transition representation with pinned rules | `combat-prediction-v1`, schema 2, `demo-adaptation-v2`, CounterplayV1; four replayable contexts, twelve legal branches and forty-eight horizon samples. The representation/visibility section defines omitted private data and hidden-order ambiguity. |
| Prediction/planning integration behind the core AI interface | Integration below specifies a versioned predictor outside the deterministic core, bounded existing Tactic proposals through AI jobs/ModelResult/CompleteAi, core-owned damage and explicit rejection/fallback. This is a proposed integration contract, not a deployed learned predictor. |
| Scripted, typed-model and feasible learned comparison, or explain the missing artifact | Existing scripted choices and two exact historical accepted model choices are compared with simulator branches and persistence. The measured local rules-prompted LLM proxy produced no valid predictions in 24 bounded attempts. A game-trained/calibrated artifact and held-out data are absent; the bounded training experiment below specifies the next step. |
| Transition/outcome error, legality, action quality/counterplay, latency and expected cost | The retained report includes persistence error/breach misses, legal actions, actual chalk spending, declared idle-rollout score/regret, measured timings, historical token use and a labeled session-token estimate. Proxy accuracy is unavailable, rather than treated as zero error. Human counterplay and headset/energy cost are explicitly unmeasured. |
| Reproducible inputs/results; measured values separate from estimates | The offline driver audits the frozen source history/results, repeats the dataset and records hashes, source state, host and executable. Clean integration retained the original dataset hash and failed proxy evidence. |
| Actionable go/defer and bounded follow-up | Defer production learned transition prediction; keep authoritative simulation/typed selection. A separately labeled slower proxy diagnostic and proposed 2,000-trajectory, 30-minute local CPU experiment have explicit evaluation criteria. Neither has been run or implicitly authorized by this audit. |

This completes the research issue, not the live-rival quality or hardware acceptance criteria of the first-playable milestone.

## Reproduce

```sh
python3 tools/evaluate_world_model.py --output /tmp/rithmatics-world-model
# Optional: existing local Ollama model, at most 24 calls, no downloads/hosted inference:
python3 tools/evaluate_world_model.py --llm-proxy-model command-r7b:latest --output /tmp/rithmatics-world-model-llm
```

Use a fresh directory. The normal benchmark makes no model calls. It audits an unchanged copy of the checked-in synthetic-player v5 history, verifies both recorded model jobs/results against the published inference artifact, and reconstructs their exact pre-decision states. The pending model job is expired before comparing alternative actions. The original observed decision remains labeled as historical model evidence, not new inference on an altered state.

The integration tool builds offline for the installed Rust host, pins its output under `target/`, and runs Cargo's reported executable. Its report records host, executable hash and Python driver hash, so Android/WASM Cargo target overrides cannot silently select a stale native binary. CI exercises the offline path with conflicting ambient build-target/output settings.

For each state, fork the three existing legal rival actions and advance the authority with no further human/rival decisions. Two additional interventions add a held scout on the round-wave path and three accepted round probes to prepare a nearly breached circle. No model policy is invented for those new contexts. Each branch spends its actual 600 chalk. All resulting command/event trajectories replay, and a second same-host extraction must reproduce the complete dataset after excluding performance measurements. Source history, inference artifact, dataset, source commit and dirty status are recorded. This is not universal cross-platform determinism evidence.

## Representation and visibility

`combat-prediction-v1` pins schema 2, `demo-adaptation-v2`, CounterplayV1, 60 ticks/s and horizons 30/42/180/360 ticks. Each sample carries a proposed visible observation, one of ProbeWeakArc/PressureBrace/SendChalkling, horizon, 48 local remaining-resistance losses, terminal/breach outcome, accepted trajectory and replay inputs. Terminal states are absorbing; observed tick and early termination are explicit.

The proposed predictor view contains circle centers/radii, arc quality/material/support/damage and braces, observed scout/wave positions and velocities, scout health/size, phase, logical tick and the rival's own chalk. It excludes human inventory/vitality, hidden future routes/orders, dialogue, rewards, pending model work and relationship memory. Privacy tests verify that changing private player resources does not change the view, and identical current scout observations cannot reveal different future routes. Native/default sera-v5 tactical observations remain count-based; the separate opt-in [sera-v11 spatial contract](SPATIAL_TACTICS.md) now supplies visible geometry and action paths. Neither deploys this predictor view or transition model. Prediction integration still needs an explicitly versioned observation/visibility contract.

The view is partially observable. Observed velocity cannot establish a hidden future order, and the human may act during real combat. Training must model uncertainty or declare a future-input policy. This benchmark declares human idleness and no extra rival actions; it does not measure human counterplay choices, sensor noise or opponent prediction.

## Baselines and metrics

- **Scripted policy:** the existing `next_rival_command(..., false)` chooses a legal action on the reconstructed state.
- **Historical typed model:** actual accepted v5 chat selections on the two exact original states, with job/result/hash/token evidence. There are no new model choices on the interventions.
- **Counterfactual oracle:** authoritative simulator branches establish outcomes and a hindsight upper bound. This uses privileged state and is not a learned predictor or a fair claim about a partially observed deployed policy.
- **Persistence predictor:** predicts zero local resistance loss and no breach. It is a deliberately nonlearned floor.
- **Optional rules-prompted LLM proxy:** predicts 48 losses and breach at 360 ticks from the proposed view, action and explicit adaptation rules. This is in-context prediction by a pretrained text model, not a model trained on our combat trajectories or learned physics evidence.

Report per-arc absolute error, total resistance-loss error, breach errors, legal action counts, chalk spending, policy score/regret, latency and cost. Low per-arc MAE can conceal a large local mistake because most of 48 arcs are untouched. Sampled horizons from one branch are correlated; do not count them as independent matches.

The research action score is depleted local resistance at 360 ticks plus 12 for a breach. Regret is the best of three branch scores minus the chosen score. This arbitrary evaluation objective is not a new gameplay rule, win-rate estimate or optimal policy recommendation. A scout can look best under an idle six-second rollout while a quicker wave offers better real counterplay. Guard interception and a damaged-circle breach are explicit fixture controls.

Per-branch latency includes in-memory authority processing and feature projection, excluding prefix replay, final audit and file I/O. Model evidence separately reports historical readiness/attack ticks and wall time to the scheduled action; scheduled action time is not pure inference latency. New LLM proxy calls record whole-request latency, output bounds failures and token usage. Their 12-case, two-attempt maximum is 24 local requests; invalid/unavailable output is never scored as a correct prediction. The same simulation cases must also be reported for the persistence baseline when comparing a subset of valid model outputs.

Existing local weights incur no provider bill. Electricity, memory/thermal cost and headset viability are unmeasured. The 11,232-token estimate for 16 successful tactical calls extrapolates two observed 702-token requests; it excludes dialogue/retries and is not an enforced session budget or a hosted price quote. Offline replay and oracle extraction require zero inference calls.

## Integration and decision

Keep predictions and hosting outside deterministic core logic. A future predictor estimates local loss/outcome/uncertainty from a versioned visible context and a candidate legal action. A planner chooses a bounded existing Tactic, then submits it through the pinned AI job/ModelResult/CompleteAi path. The core still validates legality, actor, timing, current visible context and chalk, and computes all actual geometry/damage. Predictions cannot directly emit damage, reward or inventory events. A new observation/model contract must be pinned rather than rewriting v5. Reject malformed, out-of-budget, stale or out-of-distribution results and retain the existing fallback.

Provisional decision: **defer a production learned transition model** while retaining typed tactical actions and authoritative geometry. No game-dynamics-trained artifact, training corpus with a held-out split, calibration evidence or headset latency measurement exists. Small simulator rollouts alone do not fill those gaps. The optional LLM proxy provides an additional measured comparison, not a promotion criterion by itself. Clean measurements and the final research decision are recorded with this PR.

Next bounded experiment: generate 2,000 accepted synthetic trajectories covering geometry families, local damage/repair, scout contact and moving attacks. Split by entire encounter and geometry family before fitting; never split horizons from the same trajectory across train/test. Fit a small action-conditioned predictor for 48 losses plus breach/uncertainty with a 30-minute local CPU budget and no paid jobs. Compare it with persistence and the LLM proxy on held-out inputs, including hidden-order aliasing and active-human interventions. Proposed promotion thresholds: all outputs bounded/legal; lower held-out local/outcome error than the baselines; calibrated uncertainty; lower action regret under declared interventions; and a measured inference benefit over bounded simulation. These are proposed research criteria, not results. If it does not improve action quality or latency, retain simulation/typed selection and record defer.

The initial proxy-v1 attempt was stopped after raw responses showed `finish_reason: length`: its 192-token output ceiling truncated the required 48-number vector. The [partial artifact](../fixtures/planning/llm-proxy-v1-truncated.json) is a harness failure, not a complete semantic comparison. Proxy-v2 raises the ceiling to 384 and encodes the same arc fields in arrays with explicit column names, preserving all observation data while reducing repeated JSON keys. The 12-second request bound and 24-call cap remain unchanged.

If the default 12-second transport ceiling prevents any output, use `--proxy-timeout-seconds 30` explicitly to characterize prediction accuracy outside the realtime budget. This changes the recorded research timeout, not the observation, prompt, validation or expected result. Both runs must remain labeled separately; a successful slow prediction is not admissible evidence of meeting the live three-second tactical prefetch window. The request count remains capped at 24.

## Clean measurement and research decision

The clean `5a494d5` [recorded run](../fixtures/planning/command-r7b-world-model-v2-12s.json) covers four contexts, 12 accepted actions and 48 horizon samples. The full dataset repeats identically on this native host, and every command/event trajectory replays. All actions spend 600 chalk. Persistence has mean per-arc absolute error 0.0363 and total-loss absolute error 1.7407; it misses eight sampled breach labels (correlated horizons across three fragile-circle branches, not eight independent duels).

On the two exact historical contexts, the scripted and typed-model policies select the same round→saw actions. Both policies have six-second idle-rollout regret 3 in the plain context and 2 in the braced context. A scout depletes 6 resistance in that artificial window versus wave losses 3/4. That does not prove a better deployed tactic: human responses and speed preferences are omitted. In the held-scout control all three branches inflict zero circle loss; the guard intercepts waves/fights the scout. The damaged-circle control breaches under all three actions at different times.

Measured per-branch timing and scope are in the raw report; they include authority/feature work and are not production render-loop timing. Historical tactical readiness was observed at ticks 163/137, with actions at 184/181 (3.096/3.051 seconds from start). Historical requests consumed 702 tokens each, including output. These are two samples, not new inference or a general latency estimate.

The new rules-prompted R7B transition proxy exhausted all 24 bounded calls and had 0/12 valid predictions under the 12-second request limit. Every attempt timed out. Prediction-error metrics are unavailable; zero error counts over an empty valid subset must not be read as accuracy. There is no model-quality pass. The optional 30-second diagnostic is available but not measured here, and cannot establish fitness for the live three-second tactical prefetch window.

Decision: **defer production learned transition prediction**. The benchmark and available baselines provide a concrete research path; no game-trained/calibrated dynamics artifact or held-out evidence exists, and the available language-model proxy did not supply predictions within the stated limit. Keep authoritative simulation and typed tactical selection. Next, first use the explicitly slower diagnostic to characterize proxy errors, then run the bounded held-out training experiment above only if a predictor could improve action quality/latency. This closes a bounded research evaluation, not the larger generative-combat vision or the first-playable milestone.

## Integration into the current demo

The owner merged [research PR #33](https://github.com/bobby/rithmatics/pull/33) into its original feature base. This integration carries that accepted benchmark and retained measurements into the active demo stack above the desktop walkthrough. Historical proxy failures remain historical; no new inference, model download or training run is needed to reproduce the offline path.

The clean `96e15c4` [offline integration report](../fixtures/planning/world-model-integration-v1.json) repeats all four contexts, twelve actions and forty-eight horizon samples. Its dataset SHA-256 exactly matches the original `52f9bff6854bd3ba673da067b854400bd982ea513d008470a1d7ff0fb823ee73`; all policies, horizon metrics, source-history/inference-artifact hashes and recorded model measurements match. Full workspace validation passes 161 tests, formatting and all-target clippy. The proxy was not run and new inference/training counts are zero. Independent integration review approved after correcting host/executable selection and independently repeating the override check. Preserve the earlier measurement as provenance rather than replacing its failed model results with a new no-inference report. The newer spatial tactical context and client features do not imply that learned prediction was adopted.
