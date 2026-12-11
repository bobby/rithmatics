use game_core::{geometry::circle_fixture, simulation::*, wave::*};
use state_local::LocalAuthority;

fn prepare(authority: &mut LocalAuthority) {
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
}

#[test]
fn replay_explains_the_actual_decisive_arc_without_mutating_the_authority() {
    let mut authority = LocalAuthority::memory();
    prepare(&mut authority);
    for _ in 0..6 {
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
            .command(Actor::System, Command::Advance { ticks: 60 })
            .unwrap();
        if authority.state().phase == Phase::Won {
            break;
        }
    }
    assert_eq!(authority.state().phase, Phase::Won);
    let live = authority.state().clone();
    let review = authority.last_breach_review().unwrap();
    assert_eq!(review.actor, Actor::Rival);
    assert_eq!(Some(review.arc), live.memory.last_breached_arc);
    assert_eq!(review.before.phase, Phase::Dueling);
    assert_eq!(review.after.phase, Phase::Won);
    let before = &review.before.rival.defense.as_ref().unwrap().arcs[review.arc];
    let after = &review.after.rival.defense.as_ref().unwrap().arcs[review.arc];
    assert_eq!(review.before_resistance, before.remaining());
    assert!(before.remaining() > 0.0 && after.remaining() == 0.0);
    assert_eq!(after.damage - before.damage, review.damage);
    assert_eq!(*authority.state(), live);
    authority.command(Actor::Player, Command::Rematch).unwrap();
    assert_eq!(authority.last_breach_review().unwrap().arc, review.arc);
}

#[test]
fn concession_allows_recovery_even_while_paused_without_inventing_a_breach() {
    let mut authority = LocalAuthority::memory();
    assert!(authority.command(Actor::Player, Command::Concede).is_err());
    prepare(&mut authority);
    authority
        .command(Actor::System, Command::SetPaused { paused: true })
        .unwrap();
    authority.command(Actor::Player, Command::Concede).unwrap();
    assert_eq!(authority.state().phase, Phase::Lost);
    assert_eq!(authority.state().memory.encounters, 1);
    assert_eq!(authority.state().memory.last_breached_arc, None);
    assert!(authority.last_breach_review().is_none());
    assert!(authority.command(Actor::Player, Command::Concede).is_err());
    authority.command(Actor::Player, Command::Refill).unwrap();
    authority.command(Actor::Player, Command::Rematch).unwrap();
    assert_eq!(authority.state().phase, Phase::Preparing);
    assert!(!authority.state().paused);
    assert_eq!(authority.state().player.chalk, INITIAL_CHALK);
}
