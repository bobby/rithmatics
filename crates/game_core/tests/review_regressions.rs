use game_core::{Vec2, Vec3, chalkling::*, drawing::*, geometry::*, simulation::*};

fn execute(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let events = state
        .decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor,
            command,
        })
        .unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}

#[test]
fn movement_commands_cannot_reset_an_existing_scout_attack_deadline() {
    let mut state = State {
        phase: Phase::Dueling,
        tick: 100,
        ..State::default()
    };
    let arc = 0;
    let position = state.rival.defense.as_ref().unwrap().point_on_arc(arc);
    let sketch = ScoutSketch::diamond(position);
    state.chalklings.push(Chalkling {
        id: 1,
        owner: Actor::Player,
        outline: sketch.outline,
        radius: sketch.radius,
        health: SCOUT_HEALTH,
        mode: Chalkling::attack_mode(position, position, arc, 99),
        next_attack_tick: 160,
    });
    for order in [ScoutOrder::Hold, ScoutOrder::Attack] {
        execute(&mut state, Actor::Player, Command::OrderScouts { order });
        assert_eq!(state.chalklings[0].next_attack_tick, 160);
    }
    let events = execute(&mut state, Actor::System, Command::Advance { ticks: 1 });
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::ArcDamaged { .. }))
    );
}

#[test]
fn changing_surface_identity_or_revision_lifts_and_starts_a_separate_stroke() {
    let mut drawing = FingerDrawing::default();
    let mut surface = Surface::tabletop();
    let sample = |time_us| FingerSample {
        time_us,
        frame_id: 1,
        position: Vec3::ZERO,
        tracked: true,
        engaged: true,
    };
    drawing.sample(sample(1), surface);
    surface.id = 2;
    assert_eq!(
        drawing.sample(sample(10_000), surface),
        DrawingUpdate::Interrupted
    );
    assert!(matches!(
        drawing.sample(sample(20_000), surface),
        DrawingUpdate::Point {
            begins_stroke: true,
            ..
        }
    ));
    surface.revision += 1;
    assert_eq!(
        drawing.sample(sample(30_000), surface),
        DrawingUpdate::Interrupted
    );
    assert!(matches!(
        drawing.sample(sample(40_000), surface),
        DrawingUpdate::Point {
            begins_stroke: true,
            ..
        }
    ));
}

#[test]
fn repair_credits_only_in_band_length_and_is_invariant_to_polyline_sampling() {
    let defense = Defense::analyze(&circle_fixture(PLAYER_CENTER, 0.3, 0.0)).unwrap();
    let from = PLAYER_CENTER + Vec2::new(0.3, -3.0);
    let to = PLAYER_CENTER + Vec2::new(0.3, 3.0);
    let sparse = defense.repair_lengths(&[from, to]);
    let dense = defense.repair_lengths(
        &(0..=600)
            .map(|i| from.lerp(to, i as f32 / 600.0))
            .collect::<Vec<_>>(),
    );
    assert!(sparse.iter().map(|(_, length)| length).sum::<f32>() < 0.5);
    assert!(
        sparse.len() > 1,
        "repair is apportioned across crossed arcs"
    );
    for arc in 0..ARC_COUNT {
        let length = |values: &[(usize, f32)]| {
            values
                .iter()
                .find(|(index, _)| *index == arc)
                .map_or(0.0, |(_, value)| *value)
        };
        assert!(
            (length(&sparse) - length(&dense)).abs() < 0.0001,
            "arc {arc}"
        );
    }
}
