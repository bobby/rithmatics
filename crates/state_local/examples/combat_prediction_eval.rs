//! Offline planning benchmark: accepted replay inputs, not a learned world model.
use game_core::{
    RULESET, SCHEMA_VERSION,
    ai::{JobKind, ModelOutput, next_rival_command},
    chalkling::{ScoutOrder, ScoutSketch},
    simulation::*,
};
use serde_json::{Value, json};
use state_local::{Batch, LocalAuthority};
use std::{error::Error, fs, path::PathBuf, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ACTIONS: [Tactic; 3] = [
    Tactic::ProbeWeakArc,
    Tactic::PressureBrace,
    Tactic::SendChalkling,
];
const HORIZONS: [u64; 4] = [30, 42, 180, 360];

fn replay(batches: &[Batch]) -> Result<LocalAuthority> {
    let mut authority = LocalAuthority::memory();
    for batch in batches {
        if authority.execute(batch.request.clone())? != batch.events {
            return Err("Accepted source events changed on replay".into());
        }
    }
    Ok(authority)
}

/// Proposed predictor input. Deliberately excludes human chalk/HP, model memory/dialogue,
/// event payloads, pending jobs and the complete privileged simulation State.
fn visible(state: &State) -> Value {
    let circle = |fighter: &Fighter| {
        fighter.defense.as_ref().map(|defense| {
            json!({
                "center":defense.center,"radius":defense.radius,
                "arcs":defense.arcs,"braces":defense.braces
            })
        })
    };
    json!({"schema_version":SCHEMA_VERSION,"ruleset":RULESET,"profile":state.rival_profile,
        "tick":state.tick,"phase":state.phase,"own_chalk":state.rival.chalk,
        "human_circle":circle(&state.player),"rival_circle":circle(&state.rival),
        "scouts":state.chalklings.iter().map(|scout|json!({"owner":scout.owner,
            "position":scout.position_at(state.tick),"radius":scout.radius,"health":scout.health,
            "observed_velocity":(scout.position_at(state.tick)-scout.position_at(state.tick.saturating_sub(1)))*60.0})).collect::<Vec<_>>(),
        "waves":state.projectiles.iter().map(|wave|json!({"owner":wave.owner,"tool":wave.tool,"position":wave.position_at(state.tick),"observed_velocity":(wave.position_at(state.tick)-wave.position_at(state.tick.saturating_sub(1)))*60.0})).collect::<Vec<_>>()})
}

fn resistance(state: &State) -> Vec<f32> {
    state
        .player
        .defense
        .as_ref()
        .expect("circle retained after breach")
        .arcs
        .iter()
        .map(|arc| arc.remaining())
        .collect()
}

fn damage(before: &State, after: &State) -> Vec<f32> {
    resistance(before)
        .iter()
        .zip(resistance(after))
        .map(|(before, after)| (before - after).max(0.0))
        .collect()
}

fn act(authority: &mut LocalAuthority, tactic: Tactic) -> Result<()> {
    authority.command(Actor::Rival, Command::RivalPlan { tactic })?;
    Ok(())
}

fn advance(authority: &mut LocalAuthority, target: u64) -> Result<()> {
    while authority.state().tick < target && authority.state().phase == Phase::Dueling {
        let ticks = (target - authority.state().tick).min(120) as u32;
        authority.command(Actor::System, Command::Advance { ticks })?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        return Err("Usage: combat_prediction_eval FRESH_DIRECTORY SOURCE_HISTORY".into());
    }
    let directory = PathBuf::from(&args[0]);
    fs::create_dir(&directory)?; // Never overwrite an evaluation or mutate its source.
    let path = directory.join("source.json");
    fs::copy(&args[1], &path)?;
    let source = LocalAuthority::open_existing(&path)?;
    source.verify_history()?;
    if source.state().ruleset != RULESET {
        return Err("Unexpected source rules".into());
    }
    let mut contexts = Vec::new();
    for (index, batch) in source.batches().iter().enumerate() {
        let Command::CompleteAi { result } = &batch.request.command else {
            continue;
        };
        let ModelOutput::Tactic { tactic } = result.output else {
            continue;
        };
        let mut prefix = replay(&source.batches()[..index])?;
        let job = prefix
            .state()
            .pending_ai
            .iter()
            .find(|job| job.id == result.job_id)
            .ok_or("Recorded tactic is missing its job")?
            .clone();
        if job.kind != JobKind::Tactic || !result.valid_for(&job) {
            return Err("Invalid recorded model decision".into());
        }
        prefix.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
        contexts.push((
            format!("recorded-encounter-{}", job.observation.encounter),
            prefix.batches().to_vec(),
            Some(tactic),
            Some(json!({"job":job,"result":result})),
        ));
    }
    if contexts.len() != 2 {
        return Err("Expected the two recorded v5 decisions".into());
    }
    // Controlled, explicitly counterfactual interventions on the first recorded state.
    let plain = contexts[0].1.clone();
    let mut guarded = replay(&plain)?;
    let mut preview = replay(&plain)?;
    act(&mut preview, Tactic::ProbeWeakArc)?;
    let wave = &preview.state().projectiles[0];
    let position = wave.to + (wave.from - wave.to).normalize() * 0.08;
    guarded.command(
        Actor::Player,
        Command::Draw {
            tool: Tool::Chalkling,
            points: ScoutSketch::diamond(position)
                .outline
                .iter()
                .map(|point| *point + position)
                .collect(),
        },
    )?;
    guarded.command(
        Actor::Player,
        Command::OrderScouts {
            order: ScoutOrder::Hold,
        },
    )?;
    contexts.push((
        "intervention-held-scout".into(),
        guarded.batches().to_vec(),
        None,
        None,
    ));
    let mut damaged = replay(&plain)?;
    for _ in 0..3 {
        act(&mut damaged, Tactic::ProbeWeakArc)?;
        let due = damaged.state().next_rival_tick;
        advance(&mut damaged, due)?;
    }
    if damaged.state().phase != Phase::Dueling || !damaged.state().projectiles.is_empty() {
        return Err("Damaged-circle preparation failed".into());
    }
    contexts.push((
        "intervention-damaged-circle".into(),
        damaged.batches().to_vec(),
        None,
        None,
    ));

    let mut results = Vec::new();
    let mut timings = Vec::new();
    for (name, batches, recorded, evidence) in contexts {
        let base = replay(&batches)?;
        let before = base.state().clone();
        let Some((Actor::Rival, Command::RivalPlan { tactic: scripted })) =
            next_rival_command(&before, false)
        else {
            return Err("Scripted policy is not ready".into());
        };
        let mut outcomes = Vec::new();
        for tactic in ACTIONS {
            let mut run = replay(&batches)?;
            let start_batch = run.batches().len();
            let started = Instant::now();
            act(&mut run, tactic)?;
            if before.rival.chalk - run.state().rival.chalk != 600 {
                return Err("Action did not spend exactly its declared chalk".into());
            }
            let mut transitions = Vec::new();
            for horizon in HORIZONS {
                advance(&mut run, before.tick + horizon)?;
                let after = run.state();
                let delta = damage(&before, after);
                let sum: f32 = delta.iter().sum();
                // Nonlearned persistence predictor: no resistance change and no breach.
                let loss_error =
                    delta.iter().map(|value| value.abs()).sum::<f32>() / delta.len() as f32;
                transitions.push(json!({"horizon_ticks":horizon,"observed_tick":after.tick,
                    "terminal_before_horizon":after.tick<before.tick+horizon,
                    "after":visible(after),"local_resistance_loss":delta,"total_resistance_loss":sum,
                    "breach":after.phase==Phase::Lost,
                    "persistence_predictor":{"per_arc_mae":loss_error,
                        "total_loss_absolute_error":sum,"breach_error":after.phase==Phase::Lost}}));
            }
            let simulation_seconds = started.elapsed().as_secs_f64();
            timings.push(
                json!({"case":name,"tactic":tactic,"branch_eval_seconds":simulation_seconds}),
            );
            let trajectory = run.batches()[start_batch..].to_vec();
            let mut recovered = replay(&batches)?;
            for batch in &trajectory {
                if recovered.execute(batch.request.clone())? != batch.events {
                    return Err("Counterfactual transition did not replay".into());
                }
            }
            if recovered.state() != run.state() {
                return Err("Counterfactual final state changed".into());
            }
            run.verify_history()?;
            let last = transitions.last().ok_or("no transitions")?;
            // Research objective only: maximize depleted local resistance, then reward breach.
            let score = last["total_resistance_loss"]
                .as_f64()
                .ok_or("missing loss")?
                + if last["breach"] == true { 12.0 } else { 0.0 };
            outcomes.push(json!({"tactic":tactic,"legal":true,"chalk_cost":600,
                "score":score,"transitions":transitions,"trajectory":trajectory,"replay_matches":true}));
        }
        let best = outcomes
            .iter()
            .map(|row| row["score"].as_f64().unwrap())
            .fold(0.0, f64::max);
        let policy = |tactic: Tactic| {
            let row = outcomes
                .iter()
                .find(|row| row["tactic"] == json!(tactic))
                .unwrap();
            json!({"tactic":tactic,"score":row["score"],"regret":best-row["score"].as_f64().unwrap(),"legal":true})
        };
        results.push(json!({"case":name,"before":visible(&before),"source_prefix":batches,
            "recorded_model_evidence":evidence,"policies":{"scripted":policy(scripted),
                "recorded_typed_model":recorded.map(policy),"oracle_best_score":best},"actions":outcomes}));
    }
    let held = results
        .iter()
        .find(|case| case["case"] == "intervention-held-scout")
        .ok_or("missing guard case")?;
    if held["actions"][0]["transitions"][1]["total_resistance_loss"] != 0.0 {
        return Err("Controlled scout failed to intercept the round probe".into());
    }
    let transitions: Vec<_> = results
        .iter()
        .flat_map(|case| case["actions"].as_array().unwrap())
        .flat_map(|row| row["transitions"].as_array().unwrap())
        .collect();
    let mean = |key: &str| {
        transitions
            .iter()
            .map(|row| row["persistence_predictor"][key].as_f64().unwrap())
            .sum::<f64>()
            / transitions.len() as f64
    };
    let report = json!({"benchmark_version":"combat-prediction-v1","schema_version":SCHEMA_VERSION,"ruleset":RULESET,
        "profile":"CounterplayV1","horizons":HORIZONS,"tick_rate":60,"cases":results,"timings":timings,
        "summary":{"contexts":results.len(),"actions":results.len()*ACTIONS.len(),"transitions":transitions.len(),
            "persistence_per_arc_mae":mean("per_arc_mae"),"persistence_total_loss_mae":mean("total_loss_absolute_error"),
            "persistence_breach_errors":transitions.iter().filter(|row|row["persistence_predictor"]["breach_error"]==true).count(),
            "legal_actions":results.len()*ACTIONS.len(),"replay_matches":true},
        "learned_transition_model":{"status":"not_evaluated","reason":"No game-dynamics-trained model artifact is available. General dialogue weights are not an evaluated transition predictor."},
        "decision":"defer learned prediction; retain typed actions and authoritative geometry; collect held-out trajectories before training"});
    fs::write(
        directory.join("transitions.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("RITHMATICS_WORLD_MODEL_EVAL_OK {}", report["summary"]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::{
        Vec2,
        chalkling::{Chalkling, ScoutMode},
    };

    #[test]
    fn predictor_view_omits_private_inventory_memory_and_rewards() {
        let original = State::default();
        let mut changed = original.clone();
        changed.player.chalk = 123;
        changed.player.vitality = 7;
        changed.memory.encounters = 999;
        changed.dialogue = "private dialogue".into();
        assert_eq!(visible(&original), visible(&changed));
        changed.rival.chalk -= 600;
        assert_ne!(visible(&original), visible(&changed));
    }

    #[test]
    fn identical_observed_scouts_do_not_reveal_hidden_future_routes() {
        let mut state = State::default();
        let sketch = ScoutSketch::diamond(Vec2::ZERO);
        state.chalklings.push(Chalkling {
            id: 1,
            owner: Actor::Player,
            outline: sketch.outline,
            radius: sketch.radius,
            health: 3.0,
            mode: ScoutMode::Held {
                position: Vec2::ZERO,
            },
            next_attack_tick: 0,
        });
        let held = visible(&state);
        state.chalklings[0].mode = ScoutMode::Attacking {
            from: Vec2::ZERO,
            to: Vec2::Y,
            target_arc: 12,
            start_tick: 0,
            arrival_tick: 240,
        };
        assert_eq!(held, visible(&state));
        state.tick = 1;
        assert_ne!(held, visible(&state));
    }
}
