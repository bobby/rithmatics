use game_core::{Vec2, geometry::circle_fixture, simulation::*, wave::*};
use state_local::LocalAuthority;

fn prepare(authority: &mut LocalAuthority) {
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::CircleSimpleV1,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
}

fn fire(authority: &mut LocalAuthority, direction: Vec2) -> Vec<Event> {
    let before = authority.state().player.chalk;
    let events = authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::RoundWave,
                points: wave_fixture(PLAYER_CENTER, PLAYER_CENTER + direction, WaveKind::Round),
            },
        )
        .unwrap();
    let charges: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::ChalkSpent {
                actor: Actor::Player,
                amount,
            } => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(charges.len(), 1);
    assert_eq!(before - authority.state().player.chalk, charges[0]);
    events
}

#[test]
fn opposite_sides_of_front_arc_boundary_hit_only_the_selected_local_arc_and_replay() {
    for (offset, expected_arc) in [(-0.002, 35), (0.002, 36)] {
        let directory = std::env::temp_dir().join(format!(
            "rithmatics-impact-boundary-{}-{expected_arc}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("history.json");
        let mut authority = LocalAuthority::open(&path).unwrap();
        prepare(&mut authority);
        let defense = authority.state().rival.defense.as_ref().unwrap();
        let aim = defense.center + Vec2::new(offset, -defense.radius);
        let direction = aim - PLAYER_CENTER;
        let original = defense.clone();
        for hit in 1..=2 {
            let chalk_before = authority.state().player.chalk;
            let events = fire(&mut authority, direction);
            assert!(authority.state().player.chalk < chalk_before);
            let projectiles: Vec<_> = events
                .iter()
                .filter_map(|event| match event {
                    Event::ProjectileLaunched { projectile } => Some(projectile),
                    _ => None,
                })
                .collect();
            assert_eq!(projectiles.len(), 1);
            assert_eq!(projectiles[0].target_arc, expected_arc);
            let chalk_after = authority.state().player.chalk;
            let impacts = authority
                .command(Actor::System, Command::Advance { ticks: 30 })
                .unwrap();
            assert_eq!(impacts.iter().filter(|event| matches!(event, Event::ArcDamaged { actor: Actor::Rival, arc, damage } if *arc == expected_arc && *damage == 3.0)).count(), 1);
            assert_eq!(
                impacts
                    .iter()
                    .filter(|event| matches!(event, Event::ArcDamaged { .. }))
                    .count(),
                1
            );
            assert_eq!(authority.state().player.chalk, chalk_after);
            let defense = authority.state().rival.defense.as_ref().unwrap();
            for (arc, (before, after)) in original.arcs.iter().zip(&defense.arcs).enumerate() {
                if arc == expected_arc {
                    assert_eq!(after.damage, before.damage + 3.0 * hit as f32);
                    assert_eq!(after.quality, before.quality);
                    assert_eq!(after.material, before.material);
                    assert_eq!(after.support, before.support);
                    assert!(after.remaining() > 0.0);
                } else {
                    assert_eq!(after, before);
                }
            }
        }
        assert_eq!(authority.state().phase, Phase::Dueling);
        authority.verify_history().unwrap();
        authority.checkpoint().unwrap();
        let expected = authority.state().clone();
        drop(authority);
        let restored = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(restored.state(), &expected);
        restored.verify_history().unwrap();
        drop(restored);
        std::fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn near_tangent_shots_separate_local_hits_from_paid_misses() {
    for (angular_offset, should_hit) in [(-0.001, true), (0.001, false)] {
        let mut authority = LocalAuthority::memory();
        prepare(&mut authority);
        let defense = authority.state().rival.defense.as_ref().unwrap();
        let original = defense.clone();
        let distance = PLAYER_CENTER.distance(defense.center);
        // Independent tangent construction: the center-to-tangent radius is perpendicular
        // to the ray. Probe one milliradian on each side, away from float tie ambiguity.
        let angle = (defense.radius / distance).asin() + angular_offset;
        let forward = (defense.center - PLAYER_CENTER).normalize();
        let right = Vec2::new(forward.y, -forward.x);
        let direction = forward * angle.cos() + right * angle.sin();
        let chalk_before = authority.state().player.chalk;
        let events = fire(&mut authority, direction);
        assert!(authority.state().player.chalk < chalk_before);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, Event::ProjectileLaunched { .. }))
                .count(),
            usize::from(should_hit)
        );
        let after_deposition = authority.state().player.chalk;
        let impacts = authority
            .command(Actor::System, Command::Advance { ticks: 60 })
            .unwrap();
        let damaged: Vec<_> = impacts
            .iter()
            .filter_map(|event| match event {
                Event::ArcDamaged {
                    actor: Actor::Rival,
                    arc,
                    ..
                } => Some(*arc),
                _ => None,
            })
            .collect();
        assert_eq!(damaged.len(), usize::from(should_hit));
        assert_eq!(authority.state().player.chalk, after_deposition);
        let after = authority.state().rival.defense.as_ref().unwrap();
        if should_hit {
            for (arc, (before, after)) in original.arcs.iter().zip(&after.arcs).enumerate() {
                assert_eq!(
                    after.damage - before.damage,
                    if arc == damaged[0] { 3.0 } else { 0.0 }
                );
            }
        } else {
            assert_eq!(after, &original);
            assert!(authority.state().projectiles.is_empty());
        }
        authority.verify_history().unwrap();
    }
}
