//! Synthetic accepted-state diagnostics. No inference or provider I/O.
use game_core::{Vec2, ai::*, chalkling::ScoutOrder, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;
use std::path::Path;
const CASES: [&str; 4] = [
    "plain",
    "braced-after-probe",
    "scout-on-line",
    "scout-off-line",
];
fn command(a: &mut LocalAuthority, c: Command) {
    a.command(Actor::Player, c).unwrap();
}
fn advance(a: &mut LocalAuthority) {
    for ticks in [120, 60] {
        a.command(Actor::System, Command::Advance { ticks })
            .unwrap();
    }
}
fn setup(a: &mut LocalAuthority, name: &str) {
    let circle = || Command::Draw {
        tool: Tool::CircleSimpleV1,
        points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    };
    if name == "braced-after-probe" {
        command(a, circle());
        command(a, Command::StartTrainingDuel);
        advance(a);
        a.command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Tactic,
                prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
            },
        )
        .unwrap();
        let job = &a.state().pending_ai[0];
        let seed = ModelResult {
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "synthetic-fixture-not-live".into(),
            response_hash: "0".repeat(64),
            input_tokens: 0,
            output_tokens: 0,
            output: ModelOutput::Tactic {
                tactic: Tactic::ProbeWeakArc,
            },
            review_judgments: None,
        };
        a.command(Actor::System, Command::CompleteAi { result: seed })
            .unwrap();
        command(a, Command::Concede);
        command(a, Command::Rematch);
    }
    command(a, circle());
    if name == "braced-after-probe" {
        command(
            a,
            Command::Draw {
                tool: Tool::Brace,
                points: vec![
                    PLAYER_CENTER - Vec2::Y * 0.32,
                    PLAYER_CENTER + Vec2::Y * 0.32,
                ],
            },
        );
    }
    if name.starts_with("scout-") {
        let defense = a.state().player.defense.as_ref().unwrap();
        let target = defense.point_on_arc(a.state().rival_observation().player_weak_arc.unwrap());
        let center = if name == "scout-on-line" {
            target + (RIVAL_CENTER - target).normalize() * 0.08
        } else {
            PLAYER_CENTER - Vec2::X * 0.4
        };
        let points = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X, Vec2::Y]
            .map(|p| center + p * 0.04)
            .to_vec();
        command(
            a,
            Command::Draw {
                tool: Tool::Chalkling,
                points,
            },
        );
        command(
            a,
            Command::OrderScouts {
                order: ScoutOrder::Hold,
            },
        );
    }
    command(a, Command::StartTrainingDuel);
    advance(a);
    a.command(
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Tactic,
            prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
        },
    )
    .unwrap();
}
fn step(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let request = Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor,
        command,
    };
    let events = state.decide(&request).unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}
fn rollout(state: &State, tactic: Tactic) -> Value {
    let mut branch = state.clone();
    let job = branch.pending_ai[0].id;
    let mut events = step(
        &mut branch,
        Actor::System,
        Command::ExpireAi { job_id: job },
    );
    events.extend(step(
        &mut branch,
        Actor::Rival,
        Command::RivalPlan { tactic },
    ));
    let after_action = branch.clone();
    for _ in 0..3 {
        if branch.phase != Phase::Dueling {
            break;
        }
        events.extend(step(
            &mut branch,
            Actor::System,
            Command::Advance { ticks: 120 },
        ));
    }
    let damage: f32 = events
        .iter()
        .filter_map(|e| {
            if let Event::ArcDamaged {
                actor: Actor::Player,
                damage,
                ..
            } = e
            {
                Some(*damage)
            } else {
                None
            }
        })
        .sum();
    let mut observed_tick = state.tick;
    let mut first_damage = None;
    for event in &events {
        match event {
            Event::TickAdvanced { tick } => observed_tick = *tick,
            Event::ArcDamaged {
                actor: Actor::Player,
                ..
            } if first_damage.is_none() => first_damage = Some(observed_tick - state.tick),
            _ => {}
        }
    }
    json!({"tactic":tactic,"horizon_ticks":360,"player_arc_damage":damage,"first_player_arc_damage_after_ticks":first_damage,"rival_chalk_spent":state.rival.chalk-branch.rival.chalk,"after_action":after_action,"events":events,"final_state":branch})
}
fn report(a: &LocalAuthority, name: &str) -> Value {
    let state = a.state();
    let branches: Vec<_> = state
        .rival_observation()
        .legal_tactics
        .iter()
        .map(|&t| rollout(state, t))
        .collect();
    let mut baseline = state.clone();
    let job = baseline.pending_ai[0].id;
    step(
        &mut baseline,
        Actor::System,
        Command::ExpireAi { job_id: job },
    );
    json!({"case":name,"job":state.pending_ai[0],"baseline":next_rival_command(&baseline,false),"rollouts":branches,"setup":"synthetic accepted commands; braced-after-probe uses an explicitly synthetic accepted model seed, not a live inference","future":"one rival action; idle human; no further rival decisions; not a learned world model or optimal interactive policy"})
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() < 2
        || !["prepare", "apply"].contains(&args[0].as_str())
        || (args[0] == "prepare" && args.len() != 2)
        || (args[0] == "apply" && (args.len() != 3 || !CASES.contains(&args[2].as_str())))
    {
        return Err(
            "Usage: tactic_choice_eval prepare FRESH_DIRECTORY | apply DIRECTORY CASE".into(),
        );
    }
    let root = Path::new(&args[1]);
    if args[0] == "prepare" {
        std::fs::create_dir(root)?;
        for name in CASES {
            let directory = root.join(name);
            std::fs::create_dir(&directory)?;
            let mut a = LocalAuthority::open(directory.join("history.json"))?;
            setup(&mut a, name);
            a.sync_ai(&directory.join("history.ai"))?;
            std::fs::write(
                directory.join("prepared.json"),
                serde_json::to_vec_pretty(&report(&a, name))?,
            )?;
            a.verify_history()?;
        }
    } else {
        let directory = root.join(&args[2]);
        let path = directory.join("history.json");
        let mut a = LocalAuthority::open_existing(&path)?;
        let cursor = a.batches().len();
        a.sync_ai(&directory.join("history.ai"))?;
        let events: Vec<_> = a.batches()[cursor..]
            .iter()
            .flat_map(|batch| batch.events.clone())
            .collect();
        if !a.state().pending_ai.is_empty()
            || !events
                .iter()
                .any(|e| matches!(e, Event::AiCompleted { .. }))
        {
            return Err("No accepted real provider result".into());
        }
        a.checkpoint()?;
        a.verify_history()?;
        let expected = a.state().clone();
        drop(a);
        let reopened = LocalAuthority::open_existing(&path)?;
        if reopened.state() != &expected {
            return Err("Restart mismatch".into());
        }
        std::fs::write(
            directory.join("accepted.json"),
            serde_json::to_vec_pretty(
                &json!({"events":events,"state":expected,"replay_matches":true,"clock":"frozen at due tick during HTTP; not a realtime integration test"}),
            )?,
        )?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_position_alias_has_real_different_wave_outcomes() {
        let mut on = LocalAuthority::memory();
        setup(&mut on, "scout-on-line");
        let mut off = LocalAuthority::memory();
        setup(&mut off, "scout-off-line");
        assert_eq!(on.state().pending_ai[0], off.state().pending_ai[0]);
        assert_eq!(
            rollout(on.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            0.0
        );
        assert_eq!(
            rollout(off.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            3.0
        );
    }
    #[test]
    fn all_prepared_actions_are_legal_and_setup_history_is_accepted() {
        for name in CASES {
            let mut a = LocalAuthority::memory();
            setup(&mut a, name);
            a.verify_history().unwrap();
            let evidence = report(&a, name);
            assert_eq!(evidence["rollouts"].as_array().unwrap().len(), 3);
            for r in evidence["rollouts"].as_array().unwrap() {
                assert_eq!(r["rival_chalk_spent"], 600);
            }
        }
    }
}
