use game_core::{Vec2, chalk::TrainingLoadout, simulation::*};
use state_local::LocalAuthority;

#[test]
fn loadout_commit_is_atomic_and_receipts_survive_checkpoint_reopen_and_full_audit() {
    let directory = std::env::temp_dir().join(format!("rithmatics-loadout-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    let before = authority.state().clone();
    let request = Request {
        id: 1_000_000,
        expected_revision: before.revision,
        actor: Actor::Player,
        command: Command::SelectTrainingLoadout {
            loadout: TrainingLoadout::PRESETS[2],
        },
    };
    let pending = path.with_extension("pending");
    std::fs::create_dir(&pending).unwrap();
    assert!(authority.execute(request.clone()).is_err());
    assert_eq!(authority.state(), &before);
    std::fs::remove_dir(pending).unwrap();
    let events = authority.execute(request.clone()).unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: vec![Vec2::ZERO, Vec2::new(0.4, 0.0)],
            },
        )
        .unwrap();
    let spent = authority.state().clone();
    assert_eq!(spent.player.chalk, 4_600);
    assert_eq!(authority.execute(request.clone()).unwrap(), events);
    assert_eq!(
        authority.state(),
        &spent,
        "duplicate selection cannot restore spent chalk"
    );
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &spent);
    assert_eq!(authority.execute(request).unwrap(), events);
    assert_eq!(authority.state(), &spent);
    authority.command(Actor::Player, Command::Refill).unwrap();
    assert_eq!(authority.state().player.chalk, 5_000);
    authority.command(Actor::Player, Command::Rematch).unwrap();
    assert_eq!(authority.state().training_loadout, spent.training_loadout);
    assert_eq!(authority.state().player.chalk, 5_000);
    authority.verify_history().unwrap();
    drop(authority);
    std::fs::remove_dir_all(directory).unwrap();
}
