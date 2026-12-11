use game_core::{Vec2, geometry::*, simulation::*};

fn crossed(center: Vec2, count: usize) -> Vec<Vec2> {
    let mut points = circle_fixture(center, 0.32, 0.0);
    points[40..40 + count].reverse();
    points
}
fn run(state: &mut State, command: Command) {
    let request = Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor: Actor::Player,
        command,
    };
    for event in state.decide(&request).unwrap() {
        state.apply(&event);
    }
}

#[test]
fn raw_crossings_touches_and_retracing_fail_without_reinterpreting_legacy_circles() {
    for count in [2, 3, 4, 6, 12] {
        let points = crossed(Vec2::ZERO, count);
        assert!(
            Defense::analyze(&points).is_ok(),
            "legacy contract stays pinned"
        );
        assert_eq!(
            Defense::analyze_simple_v1(&points).unwrap_err(),
            GeometryError::SelfIntersection
        );
    }
    let mut overlap = circle_fixture(Vec2::ZERO, 0.32, 0.0);
    let replay = overlap[41..44].to_vec();
    overlap.splice(45..45, replay);
    assert!(Defense::analyze(&overlap).is_ok());
    assert_eq!(
        Defense::analyze_simple_v1(&overlap).unwrap_err(),
        GeometryError::SelfIntersection
    );
    let mut touching = circle_fixture(Vec2::ZERO, 0.32, 0.0);
    let contact = touching[40];
    touching.splice(
        41..41,
        [
            contact + Vec2::X * 0.0001,
            contact + Vec2::splat(0.0001),
            contact,
        ],
    );
    assert!(Defense::analyze(&touching).is_ok());
    assert_eq!(
        Defense::analyze_simple_v1(&touching).unwrap_err(),
        GeometryError::SelfIntersection
    );
    // Tiny retrace is shorter than a resampling interval: raw topology must still see it.
    let mut points = circle_fixture(Vec2::ZERO, 0.32, 0.0);
    let start = points[40];
    points.splice(41..41, [start + Vec2::X * 0.0001, start]);
    assert!(Defense::analyze(&points).is_ok());
    assert_eq!(
        Defense::analyze_simple_v1(&points).unwrap_err(),
        GeometryError::SelfIntersection
    );
}

#[test]
fn valid_flaws_noise_direction_and_repeated_samples_preserve_fit_and_integrity() {
    for radius in [0.09, 0.32, 0.6, 1.2] {
        for clockwise in [false, true] {
            let mut points = circle_fixture(Vec2::new(1.0, -0.8), radius, 0.15);
            for (index, point) in points.iter_mut().enumerate().skip(1).take(190) {
                point.x += 0.0002 * (index as f32 * 2.3).sin();
            }
            if clockwise {
                points.reverse();
            }
            let mut duplicated = Vec::new();
            for point in points {
                duplicated.extend([point; 3]);
            }
            let old = Defense::analyze(&duplicated).unwrap();
            let new = Defense::analyze_simple_v1(&duplicated).unwrap();
            assert_eq!(
                new, old,
                "valid topology must not smooth away flaws or change capacity"
            );
            assert!(new.arcs.iter().any(|arc| arc.quality < 0.8));
        }
    }
    // Exercise the declared input limit without a quadratic circle-fit resampling change.
    let dense: Vec<_> = (0..4096)
        .map(|i| {
            let t = i as f32 / 4095.0 * std::f32::consts::TAU;
            Vec2::new(t.cos(), t.sin()) * 0.32
        })
        .collect();
    assert!(Defense::analyze_simple_v1(&dense).is_ok());
}

#[test]
fn new_whole_and_streamed_input_pay_for_invalid_crossings_without_activating_defense() {
    let points = crossed(PLAYER_CENTER, 12);
    for streamed in [false, true] {
        let mut old = State::default();
        let mut new = State::default();
        for (state, tool) in [(&mut old, Tool::Circle), (&mut new, Tool::CircleSimpleV1)] {
            if streamed {
                let chunks: Vec<_> = points.chunks(64).collect();
                for (index, chunk) in chunks.iter().enumerate() {
                    run(
                        state,
                        Command::StrokeChunk {
                            stroke_id: 1,
                            tool,
                            index: index as u32,
                            points: chunk.to_vec(),
                            finish: index + 1 == chunks.len(),
                        },
                    );
                }
            } else {
                run(
                    state,
                    Command::Draw {
                        tool,
                        points: points.clone(),
                    },
                );
            }
        }
        assert!(old.player.defense.is_some());
        assert!(new.player.defense.is_none() && new.pending_stroke.is_none());
        assert_eq!(new.player.chalk, old.player.chalk);
        assert!(new.player.chalk < INITIAL_CHALK);
        assert_eq!(new.last_stroke, points);
        assert!(new.message.contains("crosses"));
    }
}
