use game_core::{geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;

#[test]
fn mixed_legacy_and_simple_circle_history_keeps_receipts_and_full_redecision_stable() {
    let directory =
        std::env::temp_dir().join(format!("rithmatics-simple-boundary-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    let mut crossing = circle_fixture(PLAYER_CENTER, 0.32, 0.0);
    crossing[40..52].reverse();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: crossing.clone(),
            },
        )
        .unwrap();
    assert!(authority.state().player.defense.is_some());
    authority.command(Actor::Player, Command::Rematch).unwrap();
    let request = Request {
        id: 1_000_000,
        expected_revision: authority.state().revision,
        actor: Actor::Player,
        command: Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: crossing,
        },
    };
    let events = authority.execute(request.clone()).unwrap();
    let rejected_geometry = authority.state().clone();
    assert!(rejected_geometry.player.defense.is_none());
    assert!(rejected_geometry.player.chalk < INITIAL_CHALK);
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &rejected_geometry);
    assert_eq!(authority.execute(request).unwrap(), events);
    assert_eq!(authority.state(), &rejected_geometry);
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::CircleSimpleV1,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.1),
            },
        )
        .unwrap();
    assert!(authority.state().player.defense.is_some());
    authority
        .command(Actor::Player, Command::StartTrainingDuel)
        .unwrap();
    authority.verify_history().unwrap();
    drop(authority);
    std::fs::remove_dir_all(directory).unwrap();
}
