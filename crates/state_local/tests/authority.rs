use game_core::{Vec2, geometry::circle_fixture, simulation::*};
use state_local::*;
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "rithmatics-test-{}-{name}.json",
        std::process::id()
    ))
}
fn draw() -> Command {
    Command::Draw {
        tool: Tool::Circle,
        points: circle_fixture(PLAYER_CENTER, 0.32, 0.1),
    }
}

#[test]
fn duplicate_is_idempotent_and_collision_cannot_spend_chalk() {
    let mut authority = LocalAuthority::memory();
    let request = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::Player,
        command: draw(),
    };
    let events = authority.execute(request.clone()).unwrap();
    let after = authority.state().clone();
    assert_eq!(authority.execute(request.clone()).unwrap(), events);
    assert_eq!(*authority.state(), after);
    let mut collision = request;
    collision.command = Command::Refill;
    assert!(matches!(
        authority.execute(collision),
        Err(StoreError::IdCollision)
    ));
    assert_eq!(*authority.state(), after);
}

#[test]
fn restart_replays_identical_state_and_excludes_competing_writer() {
    let path = path("restart");
    let _ = std::fs::remove_file(&path);
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, draw()).unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority
        .command(Actor::System, Command::Advance { ticks: 120 })
        .unwrap();
    let expected = authority.state().clone();
    assert!(matches!(
        LocalAuthority::open(&path),
        Err(StoreError::Locked)
    ));
    drop(authority);
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(*restored.state(), expected);
    drop(restored);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_write_cannot_change_memory_and_corruption_is_not_overwritten() {
    let path = path("failure");
    let _ = std::fs::remove_file(&path);
    let mut authority = LocalAuthority::open(&path).unwrap();
    // Force the temporary target to fail as a directory.
    let pending = path.with_extension("pending");
    std::fs::create_dir(&pending).unwrap();
    let before = authority.state().clone();
    assert!(authority.command(Actor::Player, draw()).is_err());
    assert_eq!(*authority.state(), before);
    std::fs::remove_dir(pending).unwrap();
    drop(authority);
    std::fs::write(&path, b"not a journal").unwrap();
    assert!(LocalAuthority::open(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"not a journal");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn exhaustion_truncates_the_stroke_and_does_not_create_magic() {
    let mut authority = LocalAuthority::memory();
    let long = Command::Draw {
        tool: Tool::Circle,
        points: (0..100)
            .map(|i| Vec2::new(if i % 2 == 0 { -3.0 } else { 3.0 }, 0.0))
            .collect(),
    };
    authority.command(Actor::Player, long).unwrap();
    assert_eq!(authority.state().player.chalk, 0);
    assert!(authority.state().player.defense.is_none());
    assert!(game_core::geometry::stroke_length(&authority.state().last_stroke) <= 20.001);
    assert!(matches!(
        authority.command(Actor::Player, draw()),
        Err(StoreError::Command(CommandError::NoChalk))
    ));
    authority.command(Actor::Player, Command::Refill).unwrap();
    assert_eq!(authority.state().player.chalk, INITIAL_CHALK);
}

#[test]
fn localized_breach_ends_encounter_and_memory_survives_rematch() {
    let mut authority = LocalAuthority::memory();
    authority.command(Actor::Player, draw()).unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    for _ in 0..8 {
        authority
            .command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: game_core::wave::wave_fixture(
                        PLAYER_CENTER,
                        RIVAL_CENTER,
                        game_core::wave::WaveKind::Saw,
                    ),
                },
            )
            .unwrap();
        authority
            .command(Actor::System, Command::Advance { ticks: 60 })
            .unwrap();
        if authority.state().phase != Phase::Dueling {
            break;
        }
    }
    assert_eq!(authority.state().phase, Phase::Won);
    assert_eq!(authority.state().memory.encounters, 1);
    let untouched = authority
        .state()
        .rival
        .defense
        .as_ref()
        .unwrap()
        .arcs
        .iter()
        .filter(|a| a.damage == 0.0)
        .count();
    assert!(untouched >= 47);
    authority.command(Actor::Player, Command::Rematch).unwrap();
    assert_eq!(authority.state().memory.encounters, 1);
    assert_eq!(authority.state().phase, Phase::Preparing);
}

#[test]
fn actor_phase_and_revision_validation_protect_the_state() {
    let mut authority = LocalAuthority::memory();
    assert!(
        authority
            .command(Actor::Player, Command::Advance { ticks: 60 })
            .is_err()
    );
    assert!(
        authority
            .command(Actor::Player, Command::StartDuel)
            .is_err()
    );
    authority.command(Actor::Player, draw()).unwrap();
    assert!(
        authority
            .execute(Request {
                id: 99,
                expected_revision: 0,
                actor: Actor::Player,
                command: Command::Refill
            })
            .is_err()
    );
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    assert!(authority.command(Actor::Player, Command::Refill).is_err());
}
