use game_core::{Vec2, wave::*};

#[test]
fn freehand_profiles_are_distinguished_and_wrong_tool_does_not_activate() {
    for kind in [WaveKind::Round, WaveKind::Saw] {
        let points = wave_fixture(Vec2::new(0.0, -0.75), Vec2::Y, kind);
        let wave = WaveStroke::analyze(&points, kind).unwrap();
        assert!(wave.direction.dot(Vec2::Y) > 0.99);
        assert!((wave.amplitude - 0.03).abs() < 0.002);
        let other = if kind == WaveKind::Round {
            WaveKind::Saw
        } else {
            WaveKind::Round
        };
        assert_eq!(
            WaveStroke::analyze(&points, other).unwrap_err(),
            WaveError::WrongProfile
        );
    }
}

#[test]
fn wave_recognition_uses_geometry_not_tracking_speed_or_world_orientation() {
    let original = wave_fixture(Vec2::ZERO, Vec2::Y, WaveKind::Round);
    let transform = |p: Vec2| Vec2::new(-p.y, p.x) + Vec2::new(0.8, -0.4);
    let mut moved: Vec<_> = original.iter().copied().map(transform).collect();
    moved.splice(12..12, std::iter::repeat_n(moved[12], 40));
    let wave = WaveStroke::analyze(&moved, WaveKind::Round).unwrap();
    assert!(wave.direction.dot(-Vec2::X) > 0.99);
    assert!(wave.slope_flatness < 0.82);
}

#[test]
fn straight_lines_loops_tiny_noise_and_nonfinite_input_do_not_make_waves() {
    let line: Vec<_> = (0..30).map(|i| Vec2::new(0.0, i as f32 * 0.02)).collect();
    assert_eq!(
        WaveStroke::analyze(&line, WaveKind::Round).unwrap_err(),
        WaveError::NotWave
    );
    let mut tiny = wave_fixture(Vec2::ZERO, Vec2::Y, WaveKind::Round);
    for p in &mut tiny {
        p.x *= 0.02;
    }
    assert!(WaveStroke::analyze(&tiny, WaveKind::Round).is_err());
    let looped = game_core::geometry::circle_fixture(Vec2::ZERO, 0.2, 0.0);
    assert!(WaveStroke::analyze(&looped, WaveKind::Round).is_err());
    let mut invalid = wave_fixture(Vec2::ZERO, Vec2::Y, WaveKind::Round);
    invalid[4] = Vec2::splat(f32::NAN);
    assert!(WaveStroke::analyze(&invalid, WaveKind::Round).is_err());
}

#[test]
fn checked_in_wave_sketches_activate_only_their_declared_profile() {
    let fixtures: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/strokes.json")).unwrap();
    for fixture in fixtures["strokes"].as_array().unwrap() {
        let kind = match fixture["tool"].as_str() {
            Some("RoundWave") => WaveKind::Round,
            Some("SawWave") => WaveKind::Saw,
            _ => continue,
        };
        let points: Vec<Vec2> = serde_json::from_value(fixture["points"].clone()).unwrap();
        WaveStroke::analyze(&points, kind).unwrap();
    }
}
