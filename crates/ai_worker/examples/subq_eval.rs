//! Offline parsing and accepted, synthetic public-memory fixtures. No provider I/O.
use game_core::{ai::*, geometry::circle_fixture, simulation::*, wave::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;
use std::path::Path;

fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).expect("valid synthetic command");
}
fn advance(a: &mut LocalAuthority, ticks: u32) {
    let mut left = ticks;
    while left > 0 && a.state().phase == Phase::Dueling {
        let step = left.min(120);
        act(a, Actor::System, Command::Advance { ticks: step });
        left -= step;
    }
}
fn encounter(a: &mut LocalAuthority, index: usize) {
    act(
        a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(a, Actor::Player, Command::StartTrainingDuel);
    if index % 3 == 2 {
        act(a, Actor::Player, Command::Concede);
        return;
    }
    for _ in 0..12 {
        if index.is_multiple_of(3) {
            act(
                a,
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                },
            );
            advance(a, 42);
        } else {
            let wait = (a.state().next_rival_tick - a.state().tick) as u32;
            advance(a, wait);
            act(
                a,
                Actor::Rival,
                Command::RivalPlan {
                    tactic: Tactic::ProbeWeakArc,
                },
            );
            advance(a, 30);
        }
        if a.state().phase != Phase::Dueling {
            return;
        }
    }
    panic!("synthetic duel must end");
}
fn public_history(a: &LocalAuthority) -> Vec<Value> {
    a.batches()
        .iter()
        .flat_map(|b| &b.events)
        .enumerate()
        .filter(|(_, e)| {
            // Deliberate observation projection: no inventory, paid strokes, seeds, jobs or supplies.
            matches!(
                e,
                Event::DefenseSet { .. }
                    | Event::ArcDamaged { .. }
                    | Event::DuelStarted
                    | Event::EncounterEnded { .. }
                    | Event::EncounterConceded
                    | Event::Rematched
                    | Event::TechniqueLearned { .. }
            )
        })
        .map(|(sequence, e)| json!({"event_sequence":sequence,"event":e}))
        .collect()
}
fn truth(a: &LocalAuthority) -> Value {
    let state = a.state();
    let memory = &state.memory;
    json!({"completed_encounters":memory.encounters,"player_wins":memory.player_wins,
        "player_losses":a.batches().iter().flat_map(|b|&b.events).filter(|e|matches!(e,Event::EncounterEnded {player_won:false,..})).count(),"last_breached_arc":memory.last_breached_arc,
        "diameter_bracing_learned":state.apprenticeship.as_ref().is_some_and(|p|p.diameter_bracing.is_some()),
        "current_encounter":state.encounter})
}
fn memory(root: &Path, owned: bool, grounded: bool) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir(root)?;
    let path = root.join("history.json");
    let mut a = LocalAuthority::open(&path)?;
    act(&mut a, Actor::Player, Command::BeginApprenticeship);
    for index in 0..16 {
        encounter(&mut a, index);
        if index == 0 {
            act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
        }
        act(&mut a, Actor::Player, Command::Rematch);
        if [7, 15].contains(&index) {
            let payload = if grounded {
                json!({"summary":a.rival_memory_summary(),"scope":"Accepted synthetic history; bounded public evidence; no player data or live models."})
            } else {
                let (summary, events) = if owned {
                    owned_memory(&a)
                } else {
                    (truth(&a), public_history(&a))
                };
                let mut payload = json!({"truth":summary,"visible_events":events,
                    "scope":"Synthetic accepted duels; public event projection; no player data or live models."});
                if owned {
                    payload["projection_version"] = json!("player-owned-memory-v2");
                }
                payload
            };
            std::fs::write(
                root.join(format!("memory-{}.json", index + 1)),
                serde_json::to_vec_pretty(&payload)?,
            )?;
        }
    }
    a.verify_history()?;
    a.checkpoint()?;
    let expected = a.state().clone();
    drop(a);
    let restored = LocalAuthority::open_existing(&path)?;
    assert_eq!(*restored.state(), expected);
    restored.verify_history()?;
    Ok(())
}

/// V2 provider projection; never rewrites domain events or original assessment fixtures.
fn owned_memory(a: &LocalAuthority) -> (Value, Vec<Value>) {
    let mut summary = truth(a);
    let learned = summary
        .as_object_mut()
        .unwrap()
        .remove("diameter_bracing_learned")
        .unwrap();
    summary["player_diameter_bracing_learned"] = learned;
    let mut events = public_history(a);
    for row in &mut events {
        if row["event"].get("TechniqueLearned").is_some() {
            row["learner"] = json!(Actor::Player);
        }
    }
    (summary, events)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 2
        && ["memory", "memory-owned-v2", "memory-grounded-v3"].contains(&args[0].as_str())
    {
        return memory(
            Path::new(&args[1]),
            args[0] == "memory-owned-v2",
            args[0] == "memory-grounded-v3",
        );
    }
    if args.len() == 3 && args[0] == "memory-request" {
        let payload: Value = serde_json::from_slice(&std::fs::read(&args[1])?)?;
        let summary = serde_json::from_value(payload["summary"].clone())?;
        println!("{}", ai_worker::memory::memory_request(&summary, &args[2]));
        return Ok(());
    }
    if args.len() != 4 || !["chat", "choice", "atomic"].contains(&args[0].as_str()) {
        return Err(
            "Usage: subq_eval memory|memory-owned-v2|memory-grounded-v3 FRESH_DIRECTORY | memory-request SUMMARY MODEL | chat|choice|atomic JOB RESPONSE PROVIDER_ID"
                .into(),
        );
    }
    let job: AiJob = serde_json::from_slice(&std::fs::read(&args[1])?)?;
    let response: Value = serde_json::from_slice(&std::fs::read(&args[2])?)?;
    let mut result = match args[0].as_str() {
        "chat" => ai_worker::parse_chat_response(&job, response)?,
        "choice" => ai_worker::parse_response(&job, response)?,
        _ => ai_worker::parse_atomic_review_response(&job, response)?,
    };
    if args[3].is_empty()
        || args[3].len() > 64
        || !args[3]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err("Invalid configured provider label".into());
    }
    result.provider_id = Some(args[3].clone());
    if !result.valid_for(&job) {
        return Err("Invalid typed result".into());
    }
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepted_memory_projection_preserves_history_but_excludes_private_inventory() {
        let mut a = LocalAuthority::memory();
        act(&mut a, Actor::Player, Command::BeginApprenticeship);
        encounter(&mut a, 0);
        act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
        act(&mut a, Actor::Player, Command::Rematch);
        encounter(&mut a, 1);
        act(&mut a, Actor::Player, Command::Rematch);
        encounter(&mut a, 2);
        let t = truth(&a);
        assert_eq!(t["completed_encounters"], 3);
        assert_eq!(t["player_wins"], 1);
        assert_eq!(t["player_losses"], 1);
        assert_eq!(t["diameter_bracing_learned"], true);
        assert!(t.get("player_diameter_bracing_learned").is_none());
        let public = serde_json::to_string(&public_history(&a)).unwrap();
        assert!(public.contains("EncounterConceded") && public.contains("TechniqueLearned"));
        assert!(
            !public.contains("ChalkChanged")
                && !public.contains("AiRequested")
                && !public.contains("StrokeChunk")
        );
        assert!(!public.contains("\"learner\""));
        let (summary, events) = owned_memory(&a);
        assert_eq!(summary["player_diameter_bracing_learned"], true);
        assert!(summary.get("diameter_bracing_learned").is_none());
        assert!(
            events
                .iter()
                .filter(|row| row["event"].get("TechniqueLearned").is_some())
                .all(|row| row["learner"] == "Player")
        );
        a.verify_history().unwrap();
    }
}
