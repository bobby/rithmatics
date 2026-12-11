use game_core::{Vec2, chalkling::*, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;

#[test]
fn wave_profile_validation_is_authoritative_and_a_two_point_line_cannot_attack() {
    let mut authority = setup(false);
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    draw(
        &mut authority,
        Tool::SawWave,
        vec![PLAYER_CENTER, RIVAL_CENTER],
    );
    assert!(authority.state().projectiles.is_empty());
    assert!(authority.state().message.contains("wave"));
    let wrong = game_core::wave::wave_fixture(
        PLAYER_CENTER,
        RIVAL_CENTER,
        game_core::wave::WaveKind::Round,
    );
    draw(&mut authority, Tool::SawWave, wrong);
    assert!(authority.state().projectiles.is_empty());
    let right =
        game_core::wave::wave_fixture(PLAYER_CENTER, RIVAL_CENTER, game_core::wave::WaveKind::Saw);
    draw(&mut authority, Tool::SawWave, right);
    assert_eq!(authority.state().projectiles.len(), 1);
}

fn draw(authority: &mut LocalAuthority, tool: Tool, points: Vec<Vec2>) {
    authority
        .command(Actor::Player, Command::Draw { tool, points })
        .unwrap();
}

fn setup(guard: bool) -> LocalAuthority {
    let mut authority = LocalAuthority::memory();
    draw(
        &mut authority,
        Tool::Circle,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
    if guard {
        draw(
            &mut authority,
            Tool::Brace,
            vec![
                PLAYER_CENTER - Vec2::Y * 0.32,
                PLAYER_CENTER + Vec2::Y * 0.32,
            ],
        );
        scout(&mut authority, PLAYER_CENTER + Vec2::Y * 0.32);
    }
    authority
}

fn scout(authority: &mut LocalAuthority, center: Vec2) {
    let sketch = ScoutSketch::diamond(center);
    draw(
        authority,
        Tool::Chalkling,
        sketch.outline.iter().map(|p| *p + center).collect(),
    );
}

fn advance(authority: &mut LocalAuthority, mut ticks: u32, batch: u32) {
    while ticks > 0 && authority.state().phase == Phase::Dueling {
        let step = ticks.min(batch);
        authority
            .command(Actor::System, Command::Advance { ticks: step })
            .unwrap();
        ticks -= step;
    }
}

/// First expose a weak arc, then brace/guard that damaged location. A rational rival
/// avoids fresh stronger brace endpoints, so a pristine circle would not test a block.
fn guard_exposed_arc() -> LocalAuthority {
    let mut authority = LocalAuthority::memory();
    let circle: Vec<_> = circle_fixture(Vec2::ZERO, 0.32, 0.18)
        .into_iter()
        .map(|p| Vec2::new(-p.y, p.x) + PLAYER_CENTER)
        .collect();
    draw(&mut authority, Tool::Circle, circle);
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    advance(&mut authority, 180, 120);
    authority
        .command(
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::ProbeWeakArc,
            },
        )
        .unwrap();
    let target = authority.state().projectiles[0].target_arc;
    advance(&mut authority, 30, 30);
    let defense = authority.state().player.defense.as_ref().unwrap();
    let point = defense.point_on_arc(target);
    let opposite = defense.center * 2.0 - point;
    draw(&mut authority, Tool::Brace, vec![opposite, point]);
    scout(&mut authority, point);
    assert!(matches!(
        authority.state().chalklings[0].mode,
        ScoutMode::Bound { .. }
    ));
    let delay = authority.state().next_rival_tick - authority.state().tick;
    advance(&mut authority, delay as u32, 120);
    authority
}

#[test]
fn drawn_scout_travels_then_bites_one_specific_arc_repeatedly() {
    let mut authority = setup(false);
    scout(&mut authority, PLAYER_CENTER);
    assert!(authority.state().projectiles.is_empty());
    let entity = authority.state().chalklings[0].clone();
    let ScoutMode::Attacking {
        arrival_tick,
        target_arc,
        ..
    } = entity.mode
    else {
        panic!("unbound scouts attack")
    };
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    advance(&mut authority, arrival_tick as u32 - 1, 120);
    assert!(
        authority
            .state()
            .rival
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .all(|arc| arc.damage == 0.0)
    );
    assert_ne!(entity.position_at(authority.state().tick), PLAYER_CENTER);
    advance(&mut authority, 1, 1);
    assert_eq!(
        authority.state().rival.defense.as_ref().unwrap().arcs[target_arc].damage,
        BITE_DAMAGE
    );
    advance(&mut authority, 60, 60);
    let defense = authority.state().rival.defense.as_ref().unwrap();
    assert_eq!(defense.arcs[target_arc].damage, BITE_DAMAGE * 2.0);
    assert_eq!(
        defense.arcs.iter().filter(|arc| arc.damage > 0.0).count(),
        1
    );
    advance(&mut authority, 1000, 120);
    assert_eq!(authority.state().phase, Phase::Won);
    assert_eq!(authority.state().memory.last_breached_arc, Some(target_arc));
}

#[test]
fn binding_hold_and_release_change_behavior_without_teleporting_or_respending() {
    let mut authority = setup(true);
    let bound = authority.state().chalklings[0].clone();
    assert!(matches!(bound.mode, ScoutMode::Bound { .. }));
    let chalk = authority.state().player.chalk;
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    advance(&mut authority, 120, 120);
    assert_eq!(
        bound.position_at(0),
        authority.state().chalklings[0].position_at(120)
    );
    authority
        .command(
            Actor::Player,
            Command::OrderScouts {
                order: ScoutOrder::Attack,
            },
        )
        .unwrap();
    let start = authority.state().chalklings[0].position_at(120);
    assert_eq!(start, bound.position_at(0));
    advance(&mut authority, 60, 60);
    let moved = authority.state().chalklings[0].position_at(180);
    assert!(moved.distance(start) > 0.3);
    authority
        .command(
            Actor::Player,
            Command::OrderScouts {
                order: ScoutOrder::Hold,
            },
        )
        .unwrap();
    advance(&mut authority, 120, 120);
    assert_eq!(authority.state().chalklings[0].position_at(300), moved);
    assert_eq!(authority.state().player.chalk, chalk);
}

#[test]
fn a_bound_guard_intercepts_a_wave_and_protects_the_circle() {
    let mut authority = guard_exposed_arc();
    let before = authority.state().player.defense.clone();
    authority
        .command(
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::ProbeWeakArc,
            },
        )
        .unwrap();
    advance(&mut authority, 30, 30);
    assert!(
        authority.state().chalklings.is_empty(),
        "3 HP guard absorbs a 3 damage wave"
    );
    assert!(authority.state().projectiles.is_empty());
    assert_eq!(authority.state().player.defense, before);
    assert!(authority.state().message.contains("intercepted"));
}

#[test]
fn guards_and_enemy_scouts_fight_on_contact_before_biting_the_circle() {
    let mut authority = guard_exposed_arc();
    let before = authority.state().player.defense.clone();
    authority
        .command(
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::SendChalkling,
            },
        )
        .unwrap();
    assert_eq!(authority.state().chalklings.len(), 2);
    advance(&mut authority, 360, 120);
    assert!(
        authority.state().chalklings.is_empty(),
        "equal scouts trade contact attacks"
    );
    assert_eq!(authority.state().player.defense, before);
}

#[test]
fn scout_motion_and_damage_do_not_depend_on_advance_batch_size() {
    let create = || {
        let mut authority = setup(false);
        scout(&mut authority, PLAYER_CENTER);
        authority
            .command(Actor::Player, Command::StartDuel)
            .unwrap();
        authority
    };
    let mut small = create();
    let mut large = create();
    advance(&mut small, 400, 1);
    advance(&mut large, 400, 120);
    assert_eq!(small.state().tick, large.state().tick);
    assert_eq!(small.state().chalklings, large.state().chalklings);
    assert_eq!(small.state().rival.defense, large.state().rival.defense);
}

#[test]
fn scout_limit_and_erased_bindings_preserve_explicit_state() {
    let mut authority = setup(true);
    for _ in 0..8 {
        scout(&mut authority, PLAYER_CENTER);
    }
    assert_eq!(authority.state().chalklings.len(), MAX_CHALKLINGS_PER_ACTOR);
    draw(
        &mut authority,
        Tool::Erase,
        vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.1],
    );
    assert!(authority.state().player.defense.is_none());
    assert!(
        !authority
            .state()
            .chalklings
            .iter()
            .any(|c| matches!(c.mode, ScoutMode::Bound { .. }))
    );
}

#[test]
fn scout_events_and_motion_replay_identically_after_restart() {
    let path = std::env::temp_dir().join(format!(
        "rithmatics-scout-replay-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let mut authority = LocalAuthority::open(&path).unwrap();
    draw(
        &mut authority,
        Tool::Circle,
        circle_fixture(PLAYER_CENTER, 0.32, 0.0),
    );
    scout(&mut authority, PLAYER_CENTER);
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    advance(&mut authority, 400, 120);
    let before = authority.state().clone();
    drop(authority);
    let loaded = LocalAuthority::open(&path).unwrap();
    assert_eq!(*loaded.state(), before);
    drop(loaded);
    std::fs::remove_file(path).unwrap();
}
