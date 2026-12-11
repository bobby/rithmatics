//! Accepted synthetic device-spool integration fixture, never provider I/O.
use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 || !["prepare", "accept"].contains(&args[0].as_str()) {
        return Err("Usage: bridge_fixture prepare|accept DIRECTORY".into());
    }
    let root = Path::new(&args[1]);
    let files = root.join("app/files");
    let path = files.join("demo-history-v2.json");
    let spool = files.join("demo-history-v2.ai");
    if args[0] == "prepare" {
        std::fs::create_dir_all(&files)?;
        if path.exists() {
            return Err("Fixture must be fresh".into());
        }
        let mut a = LocalAuthority::open(&path)?;
        for (actor, command) in [
            (
                Actor::Player,
                Command::Draw {
                    tool: Tool::CircleSimpleV1,
                    points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
                },
            ),
            (Actor::Player, Command::StartTrainingDuel),
            (Actor::System, Command::Advance { ticks: 120 }),
            (Actor::System, Command::Advance { ticks: 60 }),
            (
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Tactic,
                    prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
                },
            ),
        ] {
            a.command(actor, command)?;
        }
        a.sync_ai(&spool)?;
        let job = &a.state().pending_ai[0];
        let result = ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "recorded-bridge-fixture-not-live".into(),
            response_hash: "a".repeat(64),
            input_tokens: 0,
            output_tokens: 0,
            output: ModelOutput::Tactic {
                tactic: Tactic::PressureBrace,
            },
            review_judgments: None,
        };
        std::fs::write(
            root.join("recorded-result.json"),
            serde_json::to_vec(&result)?,
        )?;
    } else {
        let mut a = LocalAuthority::open_existing(&path)?;
        a.sync_ai(&spool)?;
        a.sync_ai(&spool)?;
        if !a.state().pending_ai.is_empty()
            || a.state().projectiles.len() != 1
            || a.state().projectiles[0].tool != Tool::SawWave
            || a.state().rival.chalk != INITIAL_CHALK - 600
        {
            return Err("No single accepted recorded bridge action".into());
        }
        a.checkpoint()?;
        a.verify_history()?;
        let expected = a.state().clone();
        drop(a);
        let reopened = LocalAuthority::open_existing(&path)?;
        if reopened.state() != &expected {
            return Err("Restart mismatch".into());
        }
        println!("RITHMATICS_BRIDGE_FIXTURE_OK");
    }
    Ok(())
}
