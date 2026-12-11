use game_core::{Vec2, geometry::circle_fixture, simulation::*, wave::*};
use state_local::LocalAuthority;

#[test]
fn lesson_reward_is_atomic_deduplicated_and_preserved_by_checkpoint_and_rematch() {
    let directory =
        std::env::temp_dir().join(format!("rithmatics-progression-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartTrainingDuel)
        .unwrap();
    for _ in 0..8 {
        authority
            .command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                },
            )
            .unwrap();
        authority
            .command(Actor::System, Command::Advance { ticks: 42 })
            .unwrap();
        if authority.state().phase != Phase::Dueling {
            break;
        }
    }
    assert_eq!(authority.state().phase, Phase::Won);
    authority.checkpoint().unwrap();
    let expected = authority.state().clone();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &expected);
    assert!(!authority.state().can_use_tool(Tool::Brace));
    let request = Request {
        id: 1_000_000,
        expected_revision: expected.revision,
        actor: Actor::Player,
        command: Command::StudyBreach { encounter: 1 },
    };
    let bytes = std::fs::read(&path).unwrap();
    let pending = path.with_extension("pending");
    std::fs::create_dir(&pending).unwrap();
    assert!(authority.execute(request.clone()).is_err());
    assert_eq!(authority.state(), &expected);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    std::fs::remove_dir(pending).unwrap();
    let granted = authority.execute(request.clone()).unwrap();
    assert_eq!(
        granted
            .iter()
            .filter(|event| matches!(event, Event::TechniqueLearned { .. }))
            .count(),
        1
    );
    assert_eq!(authority.state().player.chalk, expected.player.chalk);
    let learned = authority.state().clone();
    assert!(learned.can_use_tool(Tool::Brace));
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &learned);
    assert_eq!(authority.execute(request).unwrap(), granted);
    assert_eq!(authority.state(), &learned);
    assert!(
        authority
            .command(Actor::Player, Command::StudyBreach { encounter: 1 })
            .unwrap()
            .is_empty()
    );
    authority.command(Actor::Player, Command::Rematch).unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Brace,
                points: vec![
                    PLAYER_CENTER - Vec2::Y * 0.32,
                    PLAYER_CENTER + Vec2::Y * 0.32,
                ],
            },
        )
        .unwrap();
    assert_eq!(authority.state().braces, 1);
    authority.verify_history().unwrap();
    drop(authority);
    std::fs::remove_dir_all(directory).unwrap();
}
