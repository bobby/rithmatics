//! Accepted-game teaching contexts; provider execution stays in the worker.
use game_core::{
    Vec2, ai::*, chalkling::ScoutSketch, geometry::circle_fixture, simulation::*, wave::*,
};
use serde_json::json;
use state_local::LocalAuthority;
use std::path::PathBuf;

fn command(authority: &mut LocalAuthority, actor: Actor, command: Command) {
    authority
        .command(actor, command)
        .expect("valid evaluation command");
}
fn circle(authority: &mut LocalAuthority) {
    command(
        authority,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
}
fn advance(authority: &mut LocalAuthority, mut ticks: u64) {
    while ticks > 0 && authority.state().phase == Phase::Dueling {
        let batch = ticks.min(120) as u32;
        command(authority, Actor::System, Command::Advance { ticks: batch });
        ticks -= u64::from(batch);
    }
}
fn finish(authority: &mut LocalAuthority, win: bool) {
    command(authority, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..12 {
        if win {
            command(
                authority,
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                },
            );
            advance(authority, 42);
        } else {
            let wait = authority.state().next_rival_tick - authority.state().tick;
            advance(authority, wait);
            command(
                authority,
                Actor::Rival,
                Command::RivalPlan {
                    tactic: Tactic::ProbeWeakArc,
                },
            );
            advance(authority, 30);
        }
        if authority.state().phase != Phase::Dueling {
            break;
        }
    }
    assert_eq!(
        authority.state().phase,
        if win { Phase::Won } else { Phase::Lost }
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let reviewed = args.len() == 4 && args[3] == "reviewed";
    if !(args.len() == 3 || reviewed)
        || !matches!(args[0].as_str(), "prepare" | "apply")
        || !matches!(
            args[2].as_str(),
            "novice"
                | "learned"
                | "plain"
                | "braced"
                | "guarded"
                | "damaged"
                | "won"
                | "lost"
                | "conceded"
        )
    {
        return Err("Usage: dialogue_eval prepare|apply DIRECTORY novice|learned|plain|braced|guarded|damaged|won|lost|conceded".into());
    }
    let directory = PathBuf::from(&args[1]).join(&args[2]);
    let path = directory.join("history.json");
    let spool = directory.join("history.ai");
    if args[0] == "prepare" {
        if path.exists() {
            return Err("Use a fresh case directory; existing history is not replaced.".into());
        }
        let mut authority = LocalAuthority::open(&path)?;
        if matches!(args[2].as_str(), "novice" | "learned" | "won" | "lost") {
            command(&mut authority, Actor::Player, Command::BeginApprenticeship);
        }
        if args[2] != "novice" {
            circle(&mut authority);
            match args[2].as_str() {
                "learned" | "won" | "lost" => {
                    finish(&mut authority, args[2] != "lost");
                    if args[2] == "learned" {
                        command(
                            &mut authority,
                            Actor::Player,
                            Command::StudyBreach { encounter: 1 },
                        );
                        command(&mut authority, Actor::Player, Command::Rematch);
                        circle(&mut authority);
                    }
                }
                "braced" | "guarded" => {
                    command(
                        &mut authority,
                        Actor::Player,
                        Command::Draw {
                            tool: Tool::Brace,
                            points: vec![
                                PLAYER_CENTER - Vec2::Y * 0.32,
                                PLAYER_CENTER + Vec2::Y * 0.32,
                            ],
                        },
                    );
                    if args[2] == "guarded" {
                        let center = PLAYER_CENTER + Vec2::Y * 0.32;
                        command(
                            &mut authority,
                            Actor::Player,
                            Command::Draw {
                                tool: Tool::Chalkling,
                                points: ScoutSketch::diamond(center)
                                    .outline
                                    .iter()
                                    .map(|p| *p + center)
                                    .collect(),
                            },
                        );
                        assert_eq!(authority.state().chalklings.len(), 1);
                    }
                }
                _ => {}
            }
            if authority.state().phase == Phase::Preparing {
                command(&mut authority, Actor::Player, Command::StartTrainingDuel);
                if args[2] == "conceded" {
                    command(&mut authority, Actor::Player, Command::Concede);
                } else {
                    if args[2] == "damaged" {
                        advance(&mut authority, 180);
                        command(
                            &mut authority,
                            Actor::Rival,
                            Command::RivalPlan {
                                tactic: Tactic::ProbeWeakArc,
                            },
                        );
                        advance(&mut authority, 30);
                    }
                    command(
                        &mut authority,
                        Actor::System,
                        Command::SetPaused { paused: true },
                    );
                }
            }
        }
        command(
            &mut authority,
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: if reviewed {
                    CURRENT_REVIEWED_DIALOGUE_VERSION
                } else {
                    GUIDED_DIALOGUE_VERSION
                }
                .into(),
            },
        );
        authority.sync_ai(&spool)?;
        let job = &authority.state().pending_ai[0];
        std::fs::write(directory.join("job.json"), serde_json::to_vec_pretty(job)?)?;
    } else {
        let mut authority = LocalAuthority::open_existing(&path)?;
        let job: AiJob = serde_json::from_slice(&std::fs::read(directory.join("job.json"))?)?;
        authority.sync_ai(&spool)?;
        authority.sync_ai(&spool)?; // Publish a follow-up job created by accepting a result.
        let result = authority
            .batches()
            .iter()
            .flat_map(|batch| &batch.events)
            .find_map(|event| match event {
                Event::AiCompleted { result } if result.job_id == job.id => Some(result.clone()),
                _ => None,
            });
        if !reviewed && result.is_none() {
            return Err("No accepted dialogue result; inspect the case spool".into());
        }
        let mut jobs = std::collections::BTreeMap::new();
        let mut trace = Vec::new();
        for event in authority.batches().iter().flat_map(|batch| &batch.events) {
            match event {
                Event::AiRequested { job } => {
                    jobs.insert(job.id, job.clone());
                }
                Event::AiCompleted { result } => trace.push(
                    json!({"job":jobs.get(&result.job_id).ok_or("Missing job")?,"result":result}),
                ),
                _ => {}
            }
        }
        let expected = authority.state().clone();
        authority.verify_history()?;
        authority.checkpoint()?;
        drop(authority);
        let restored = LocalAuthority::open_existing(&path)?;
        if restored.state() != &expected {
            return Err("Dialogue checkpoint restart changed state".into());
        }
        restored.verify_history()?;
        std::fs::write(
            directory.join("report.json"),
            serde_json::to_vec_pretty(&json!({"case":args[2], "job":job, "result":result,
            "dialogue":expected.dialogue, "source":expected.dialogue_source, "replay_matches":true,
            "trace":trace,"pending":expected.pending_ai,"terminal":expected.pending_ai.is_empty()}))?,
        )?;
    }
    Ok(())
}
