use game_core::{Vec2, Vec3, drawing::*, geometry::*, physics::ray_hits_chalkling};

#[test]
fn checked_in_synthetic_strokes_match_their_declared_geometry_outcomes() {
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/strokes.json")).unwrap();
    for fixture in fixtures["strokes"].as_array().unwrap() {
        let points: Vec<Vec2> = serde_json::from_value(fixture["points"].clone()).unwrap();
        match fixture["expected"].as_str().unwrap() {
            "valid" | "valid-local-flaw" => {
                Defense::analyze(&points).unwrap();
            }
            "not-closed" => assert_eq!(
                Defense::analyze(&points).unwrap_err(),
                GeometryError::NotClosed
            ),
            _ => {}
        }
    }
}

#[test]
fn quality_identifies_local_flaw_and_damage_does_not_reduce_other_arcs() {
    let good = Defense::analyze(&circle_fixture(Vec2::ZERO, 0.4, 0.0)).unwrap();
    let mut flawed = Defense::analyze(&circle_fixture(Vec2::ZERO, 0.4, 0.2)).unwrap();
    let weak = flawed.weakest_arc();
    assert!(flawed.arcs[weak].quality < good.arcs[weak].quality - 0.15);
    let opposite = (weak + ARC_COUNT / 2) % ARC_COUNT;
    let previous = flawed.arcs[opposite].remaining();
    let capacity = flawed.arcs[weak].remaining();
    assert!(flawed.hit(weak, capacity));
    assert_eq!(flawed.arcs[opposite].remaining(), previous);
    let damage = flawed.arcs[weak].damage;
    flawed.repair(weak, 1.0);
    assert_eq!(flawed.arcs[weak].damage, damage);
    assert!(flawed.arcs[weak].remaining() > 0.0);
}

#[test]
fn geometry_preserves_translation_rotation_and_sample_density() {
    let stroke = circle_fixture(Vec2::ZERO, 0.35, 0.08);
    let original = Defense::analyze(&stroke).unwrap();
    let offset = Vec2::new(1.2, -0.8);
    let transform = |p: Vec2| Vec2::new(-p.y, p.x) + offset;
    let moved =
        Defense::analyze(&stroke.iter().copied().map(transform).collect::<Vec<_>>()).unwrap();
    assert!(moved.center.distance(transform(original.center)) < 1e-4);
    assert!((moved.radius - original.radius).abs() < 1e-4);
    let mut uneven = stroke.clone();
    uneven.splice(0..0, std::iter::repeat_n(stroke[0], 100));
    let fit = Defense::analyze(&uneven).unwrap();
    assert!(fit.center.distance(original.center) < 1e-4);
}

#[test]
fn gaps_lines_multiple_loops_and_nonfinite_strokes_are_not_defenses() {
    let mut open = circle_fixture(Vec2::ZERO, 0.4, 0.0);
    open.truncate(150);
    assert_eq!(
        Defense::analyze(&open).unwrap_err(),
        GeometryError::NotClosed
    );
    assert!(
        Defense::analyze(
            &(0..30)
                .map(|i| Vec2::new(i as f32 * 0.02, 0.0))
                .collect::<Vec<_>>()
        )
        .is_err()
    );
    let mut double = circle_fixture(Vec2::ZERO, 0.4, 0.0);
    double.extend(circle_fixture(Vec2::ZERO, 0.4, 0.0));
    assert_eq!(
        Defense::analyze(&double).unwrap_err(),
        GeometryError::NotClosed
    );
    let mut invalid = circle_fixture(Vec2::ZERO, 0.4, 0.0);
    invalid[10] = Vec2::splat(f32::NAN);
    assert_eq!(
        Defense::analyze(&invalid).unwrap_err(),
        GeometryError::InvalidPoint
    );
}

#[test]
fn diameter_support_is_local_and_does_not_accept_arbitrary_chords() {
    let mut defense = Defense::analyze(&circle_fixture(Vec2::ZERO, 0.4, 0.0)).unwrap();
    assert!(!defense.brace(&[Vec2::new(0.1, 0.1), Vec2::new(0.3, 0.1)]));
    assert!(defense.brace(&[Vec2::new(-0.4, 0.0), Vec2::new(0.4, 0.0)]));
    assert!(defense.arcs[0].support > 0.0);
    assert_eq!(defense.arcs[12].support, 0.0);
}

fn finger(time_us: u64, x: f32) -> FingerSample {
    FingerSample {
        time_us,
        frame_id: 1,
        position: Vec3::new(x, 0.0, 0.0),
        tracked: true,
        engaged: true,
    }
}

#[test]
fn dropout_frame_change_and_big_jumps_cannot_join_strokes() {
    let mut drawing = FingerDrawing::default();
    let plane = Surface::tabletop();
    assert!(matches!(
        drawing.sample(finger(1, 0.0), plane),
        DrawingUpdate::Point {
            begins_stroke: true,
            ..
        }
    ));
    let mut lost = finger(10_000, 0.01);
    lost.tracked = false;
    assert_eq!(drawing.sample(lost, plane), DrawingUpdate::Interrupted);
    assert!(matches!(
        drawing.sample(finger(20_000, 0.5), plane),
        DrawingUpdate::Point {
            begins_stroke: true,
            ..
        }
    ));
    assert_eq!(
        drawing.sample(finger(30_000, 0.9), plane),
        DrawingUpdate::Interrupted
    );
    drawing.sample(finger(40_000, 0.9), plane);
    let mut changed = finger(50_000, 0.91);
    changed.frame_id = 2;
    assert_eq!(drawing.sample(changed, plane), DrawingUpdate::Interrupted);
}

#[test]
fn invalid_planes_and_stale_samples_do_not_create_points() {
    let mut drawing = FingerDrawing::default();
    let plane = Surface::tabletop();
    drawing.sample(finger(20_000, 0.0), plane);
    assert_eq!(
        drawing.sample(finger(10_000, 0.1), plane),
        DrawingUpdate::Ignored
    );
    let mut invalid = plane;
    invalid.v = invalid.u;
    assert_eq!(
        drawing.sample(finger(30_000, 0.1), invalid),
        DrawingUpdate::Interrupted
    );
}

#[test]
fn physics_query_exposes_only_core_math_types() {
    assert!(ray_hits_chalkling(
        Vec3::ZERO,
        Vec3::NEG_Z,
        Vec3::new(0.0, 0.0, -1.0),
        0.1
    ));
    assert!(!ray_hits_chalkling(
        Vec3::ZERO,
        Vec3::X,
        Vec3::new(0.0, 0.0, -1.0),
        0.1
    ));
}
