//! Fresh v13/v5 accepted synthetic chains. No provider I/O.
use game_core::{
    Vec2, ai::*, binding::BindingPattern, geometry::circle_fixture, simulation::*, wave::*,
};
use serde_json::json;
use state_local::LocalAuthority;
use std::path::Path;
fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).expect("valid fixture command");
}
fn draw(a: &mut LocalAuthority, tool: Tool, points: Vec<Vec2>) {
    act(a, Actor::Player, Command::Draw { tool, points });
}
fn ward(a: &mut LocalAuthority) {
    draw(
        a,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    );
}
fn prepare(path: &Path, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    if path.exists() {
        return Err("Use a fresh history".into());
    }
    let mut a = LocalAuthority::open(path)?;
    match name {
        "rotation-0-listed" | "rotation-1-listed" => {
            ward(&mut a);
            let angle = if name == "rotation-0-listed" {
                0.21_f32
            } else {
                1.11_f32
            };
            let axis = Vec2::new(angle.cos(), angle.sin()) * 0.32;
            draw(
                &mut a,
                Tool::Brace,
                vec![PLAYER_CENTER - axis, PLAYER_CENTER + axis],
            );
        }
        "erased-no-ward" => {
            ward(&mut a);
            draw(
                &mut a,
                Tool::Erase,
                vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
            );
        }
        "binding-2-guide" | "binding-4-guide" | "binding-6-guide" => {
            let pattern = BindingPattern::ALL
                .into_iter()
                .find(|p| name == format!("binding-{}-guide", p.count()))
                .unwrap();
            act(
                &mut a,
                Actor::Player,
                Command::SelectBindingPatternV1 {
                    pattern: Some(pattern),
                },
            );
            ward(&mut a);
        }
        "legacy-access" => ward(&mut a),
        "locked-player" => act(&mut a, Actor::Player, Command::BeginApprenticeship),
        "learned-player" => {
            act(&mut a, Actor::Player, Command::BeginApprenticeship);
            ward(&mut a);
            act(&mut a, Actor::Player, Command::StartTrainingDuel);
            for _ in 0..12 {
                if a.state().phase != Phase::Dueling {
                    break;
                }
                draw(
                    &mut a,
                    Tool::SawWave,
                    wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                );
                act(&mut a, Actor::System, Command::Advance { ticks: 42 });
            }
            assert_eq!(a.state().phase, Phase::Won);
            act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
        }
        _ => return Err("Unknown evidence case".into()),
    }
    act(
        &mut a,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: EVIDENCE_DIALOGUE_VERSION.into(),
        },
    );
    std::fs::write(
        path.parent().unwrap().join("job.json"),
        serde_json::to_vec_pretty(&a.state().pending_ai[0])?,
    )?;
    a.verify_history()?;
    Ok(())
}
fn apply(path: &Path, result_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let result: ModelResult = serde_json::from_slice(&std::fs::read(result_path)?)?;
    let mut a = LocalAuthority::open_existing(path)?;
    // Use the ordinary command guard, then check durable duplicate receipts after reopen.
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
            &json!({"dialogue":expected.dialogue,"source":expected.dialogue_source,"pending":expected.pending_ai,"replay_matches":true,"checkpoint_reopen_matches":true,"duplicate_receipt_matches":true}),
        )?,
    )?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("Usage: evidence_chain prepare HISTORY CASE | apply HISTORY RESULT".into());
    }
    match args[0].as_str() {
        "prepare" => prepare(Path::new(&args[1]), &args[2]),
        "apply" => apply(Path::new(&args[1]), Path::new(&args[2])),
        _ => Err("Unknown operation".into()),
    }
}
