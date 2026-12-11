use game_core::{Vec2, Vec3, chalkling::*, physics::scout_interception};

#[test]
fn scout_footprint_is_validated_and_invariant_under_translation_and_rotation() {
    let original = ScoutSketch::diamond(Vec2::ZERO);
    let offset = Vec2::new(0.4, -0.7);
    let moved: Vec<_> = original
        .outline
        .iter()
        .map(|p| Vec2::new(-p.y, p.x) + offset)
        .collect();
    let sketch = ScoutSketch::analyze(&moved).unwrap();
    assert!(sketch.center.distance(offset) < 1e-5);
    assert!((sketch.radius - original.radius).abs() < 1e-5);
    let open = &moved[..moved.len() - 1];
    assert_eq!(ScoutSketch::analyze(open).unwrap_err(), SketchError::Open);
    let crossing = [
        Vec2::new(-0.1, -0.1),
        Vec2::new(0.1, 0.1),
        Vec2::new(-0.1, 0.1),
        Vec2::new(0.1, -0.1),
        Vec2::new(-0.1, -0.1),
    ];
    assert_eq!(
        ScoutSketch::analyze(&crossing).unwrap_err(),
        SketchError::Invalid
    );
    let huge: Vec<_> = original.outline.iter().map(|p| *p * 10.0).collect();
    assert!(ScoutSketch::analyze(&huge).is_err());
}

#[test]
fn swept_collision_catches_fast_and_moving_targets_without_hitting_beyond_the_segment() {
    let stationary =
        scout_interception(Vec3::ZERO, Vec3::X, Vec3::X * 0.5, Vec3::X * 0.5, 0.04).unwrap();
    assert!((stationary - 0.46).abs() < 1e-5);
    assert!(
        scout_interception(
            Vec3::ZERO,
            Vec3::X,
            Vec3::new(0.5, 0.5, 0.0),
            Vec3::new(0.5, -0.5, 0.0),
            0.04
        )
        .is_some()
    );
    assert!(scout_interception(Vec3::ZERO, Vec3::X, Vec3::X * 2.0, Vec3::X * 2.0, 0.04).is_none());
    assert!(scout_interception(Vec3::ZERO, Vec3::ZERO, Vec3::X, Vec3::X, 0.04).is_none());
}
