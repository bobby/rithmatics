//! Accepted v15 campaign prefixes and ordinary result application; no provider I/O.
use game_core::{Vec2, ai::*, geometry::circle_fixture, simulation::*};
use serde_json::json;
use state_local::LocalAuthority;
use std::path::Path;

fn prepare(path: &Path, source: &Path, count: u32) -> Result<(), Box<dyn std::error::Error>> {
    if path.exists() || ![0, 3, 8, 16].contains(&count) {
        return Err("Use a fresh history and count 0/3/8/16".into());
    }
    let original = LocalAuthority::open_existing(source)?;
    original.verify_history()?;
    let mut a = LocalAuthority::open(path)?;
    for batch in original.batches() {
        let events = a.execute(batch.request.clone())?;
        if events != batch.events {
            return Err("Prefix re-decision changed source events".into());
        }
        if (count == 0 && a.state().apprenticeship.is_some())
            || (a.state().memory.encounters == count && a.state().encounter == count + 1)
        {
            break;
        }
    }
    if a.state().memory.encounters != count || a.state().encounter != count + 1 {
        return Err("Requested accepted prefix missing".into());
    }
    if count > 0 {
        a.command(
            Actor::Player,
            Command::Draw {
                tool: Tool::CircleSimpleV1,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )?;
        for _ in 0..2 {
            a.command(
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
    }
    if count > 0 {
        let supported: Vec<_> = a
            .state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .filter(|arc| arc.support > 0.0)
            .collect();
        assert_eq!(supported.len(), 6);
        assert!(supported.iter().all(|arc| arc.support == 4.0));
    }
    let memory = Box::new(a.rival_memory_summary());
    a.command(Actor::System, Command::QueueCampaignDialogue { memory })?;
    let job = &a.state().pending_ai[0];
    assert_eq!(job.prompt_version, CAMPAIGN_DIALOGUE_VERSION);
    std::fs::write(
        path.parent().unwrap().join("job.json"),
        serde_json::to_vec_pretty(job)?,
    )?;
    a.verify_history()?;
    a.checkpoint()?;
    Ok(())
}

fn apply(path: &Path, result_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let result: ModelResult = serde_json::from_slice(&std::fs::read(result_path)?)?;
    let mut a = LocalAuthority::open_existing(path)?;
    let request = Request {
        id: a.next_command_id(),
        expected_revision: a.state().revision,
        actor: Actor::System,
        command: Command::CompleteAi { result },
    };
    let events = a.execute(request.clone())?;
    let expected = a.state().clone();
    a.verify_history()?;
    a.checkpoint()?;
    drop(a);
    let mut a = LocalAuthority::open_existing(path)?;
    assert_eq!(a.state(), &expected);
    a.verify_history()?;
    assert_eq!(a.execute(request)?, events);
    assert_eq!(a.state(), &expected);
    std::fs::write(
        path.parent().unwrap().join("accepted.json"),
        serde_json::to_vec_pretty(
            &json!({"dialogue": expected.dialogue, "source": expected.dialogue_source,
            "pending": expected.pending_ai, "replay_matches": true,
            "checkpoint_reopen_matches": true, "duplicate_receipt_matches": true}),
        )?,
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("prepare") if args.len() == 4 => {
            prepare(Path::new(&args[1]), Path::new(&args[2]), args[3].parse()?)
        }
        Some("apply") if args.len() == 3 => apply(Path::new(&args[1]), Path::new(&args[2])),
        _ => Err(
            "Usage: campaign_chain prepare FRESH_HISTORY SOURCE COUNT | apply HISTORY RESULT"
                .into(),
        ),
    }
}
