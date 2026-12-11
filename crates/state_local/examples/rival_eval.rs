//! Opt-in local evaluation driver. Provider I/O remains in the separate worker process.
use game_core::{Vec2, ai::JobKind, geometry::circle_fixture, simulation::*};
use serde_json::json;
use state_local::LocalAuthority;
use std::{collections::BTreeMap, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(args.len() == 3 || (args.len() == 4 && args[3] == "counterplay"))
        || !matches!(args[0].as_str(), "prepare" | "apply")
        || !matches!(args[2].as_str(), "plain" | "braced")
    {
        return Err("Usage: rival_eval prepare|apply DIRECTORY plain|braced [counterplay]".into());
    }
    let directory = PathBuf::from(&args[1]);
    let path = directory.join("history.json");
    if args[0] == "prepare" && args[2] == "plain" && path.exists() {
        return Err("Use a fresh evaluation directory; existing history is never replaced.".into());
    }
    let mut authority = LocalAuthority::open(&path)?;
    let spool = directory.join("history.ai");
    if args[0] == "prepare" {
        if args[2] == "braced" {
            if authority.state().encounter != 1
                || authority.state().phase != Phase::Dueling
                || !authority.state().pending_ai.is_empty()
            {
                return Err("Apply the first encounter's model results before the rematch.".into());
            }
            authority.command(Actor::Player, Command::Concede)?;
            authority.command(Actor::Player, Command::Rematch)?;
            authority.command(Actor::Player, Command::Refill)?;
        }
        authority.command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )?;
        if args[2] == "braced" {
            authority.command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::Brace,
                    points: vec![
                        PLAYER_CENTER - Vec2::Y * 0.32,
                        PLAYER_CENTER + Vec2::Y * 0.32,
                    ],
                },
            )?;
        }
        authority.command(
            Actor::Player,
            if args.len() == 4 {
                Command::StartTrainingDuel
            } else {
                Command::StartDuel
            },
        )?;
        for ticks in [120, 60] {
            authority.command(Actor::System, Command::Advance { ticks })?;
        }
        for kind in [JobKind::Tactic, JobKind::Dialogue] {
            authority.command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind,
                    prompt_version: authority.state().rival_profile.prompt_version().into(),
                },
            )?;
        }
        authority.sync_ai(&spool)?;
    } else {
        authority.sync_ai(&spool)?;
        if !authority.state().pending_ai.is_empty() {
            return Err(
                "Model results are missing or rejected; inspect the evaluation spool.".into(),
            );
        }
        let mut jobs = BTreeMap::new();
        let mut traces = Vec::new();
        for event in authority.batches().iter().flat_map(|batch| &batch.events) {
            match event {
                Event::AiRequested { job } => {
                    jobs.insert(job.id, job.clone());
                }
                Event::AiCompleted { result } => {
                    let job = jobs
                        .get(&result.job_id)
                        .ok_or("missing recorded model context")?;
                    if job.observation.encounter == authority.state().encounter {
                        traces.push(json!({"job":job, "result":result}));
                    }
                }
                _ => {}
            }
        }
        if traces.len() != 2
            || authority.state().projectiles.len() + authority.state().chalklings.len() != 1
        {
            return Err("Expected one accepted dialogue and one genuine tactical action.".into());
        }
        let state = authority.state().clone();
        drop(authority);
        let reopened = LocalAuthority::open(&path)?;
        if reopened.state() != &state {
            return Err("Restart did not preserve the accepted model outcome.".into());
        }
        let report = json!({"pattern":args[2], "encounter":state.encounter,
            "memory":state.memory, "dialogue":state.dialogue, "accepted":traces,
            "profile":state.rival_profile, "projectiles":state.projectiles, "chalklings":state.chalklings,
            "replay_matches":true});
        std::fs::write(
            directory.join(format!("{}.json", args[2])),
            serde_json::to_vec_pretty(&report)?,
        )?;
    }
    Ok(())
}
