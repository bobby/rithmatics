use game_core::{Vec2, drawing::*, geometry::*, simulation::*, stroke::*};

fn execute(state: &mut State, command: Command) -> Vec<Event> {
    let events = state
        .decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor: Actor::Player,
            command,
        })
        .unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}

fn chunk(index: u32, points: &[Vec2], finish: bool) -> Command {
    Command::StrokeChunk {
        stroke_id: 1,
        tool: Tool::Circle,
        index,
        points: points.to_vec(),
        finish,
    }
}

#[test]
fn partitions_have_identical_price_geometry_and_deposited_points() {
    let points = circle_fixture(PLAYER_CENTER, 0.32, 0.04);
    let mut outcomes = Vec::new();
    for size in [1, 2, 7, 32, MAX_CHUNK_POINTS] {
        let mut state = State::default();
        for (index, part) in points.chunks(size).enumerate() {
            execute(&mut state, chunk(index as u32, part, false));
            assert!(
                state.player.defense.is_none(),
                "unfinished geometry cannot activate"
            );
        }
        assert!(state.player.chalk < INITIAL_CHALK);
        let pending = state.pending_stroke.as_ref().unwrap();
        assert_eq!(pending.points, points);
        assert_eq!(
            INITIAL_CHALK - state.player.chalk,
            pending.length_nm.div_ceil(1_000_000) as u32
        );
        let next = pending.next_chunk;
        execute(&mut state, chunk(next, &[], true));
        assert!(state.pending_stroke.is_none());
        outcomes.push((
            state.player.chalk,
            state.player.defense.unwrap(),
            state.last_stroke,
        ));
    }
    for outcome in &outcomes[1..] {
        assert_eq!(outcome, &outcomes[0]);
    }
}

#[test]
fn fractional_cost_carries_between_chunks_and_exhaustion_clips_inside_a_segment() {
    let mut state = State::default();
    state.player.chalk = 1;
    execute(
        &mut state,
        chunk(0, &[Vec2::ZERO, Vec2::new(0.0004, 0.0)], false),
    );
    assert_eq!(state.player.chalk, 0);
    execute(&mut state, chunk(1, &[Vec2::new(0.0008, 0.0)], false));
    assert!(
        state.pending_stroke.is_some(),
        "the fractional prepaid millimeter is usable"
    );
    let events = execute(&mut state, chunk(2, &[Vec2::new(0.002, 0.0)], true));
    assert!(events.iter().any(|e| matches!(
        e,
        Event::StrokeClosed {
            reason: StrokeEnd::Exhausted,
            ..
        }
    )));
    assert_eq!(state.player.chalk, 0);
    assert!(state.player.defense.is_none() && state.pending_stroke.is_none());
    assert!((state.last_stroke.last().unwrap().x - 0.001).abs() < 1e-8);
}

#[test]
fn rejection_and_cancellation_do_not_refund_existing_marks_or_charge_rejected_input() {
    let mut state = State::default();
    execute(&mut state, chunk(0, &[Vec2::ZERO, Vec2::X * 0.1], false));
    let saved = state.clone();
    for command in [
        chunk(0, &[Vec2::X * 0.2], false),
        chunk(2, &[Vec2::X * 0.2], false),
        chunk(1, &[Vec2::splat(f32::NAN)], false),
        chunk(1, &vec![Vec2::X; MAX_CHUNK_POINTS + 1], false),
        Command::StrokeChunk {
            stroke_id: 2,
            tool: Tool::Repair,
            index: 0,
            points: vec![Vec2::X],
            finish: true,
        },
        Command::Refill,
    ] {
        assert!(
            state
                .decide(&Request {
                    id: 100,
                    expected_revision: state.revision,
                    actor: Actor::Player,
                    command
                })
                .is_err()
        );
        assert_eq!(state, saved);
    }
    execute(&mut state, Command::CancelStroke { stroke_id: 1 });
    assert_eq!(state.player.chalk, saved.player.chalk);
    assert_eq!(state.last_stroke, saved.last_stroke);
    assert!(state.player.defense.is_none() && state.pending_stroke.is_none());
    assert!(
        state
            .decide(&Request {
                id: 101,
                expected_revision: state.revision,
                actor: Actor::Player,
                command: chunk(0, &[Vec2::ZERO], true)
            })
            .is_err(),
        "closed stroke IDs cannot reopen"
    );
}

#[test]
fn total_point_limit_closes_paid_stroke_without_activation() {
    let mut state = State::default();
    for index in 0..(MAX_STROKE_POINTS / MAX_CHUNK_POINTS) {
        execute(
            &mut state,
            chunk(index as u32, &vec![PLAYER_CENTER; MAX_CHUNK_POINTS], false),
        );
    }
    assert_eq!(state.last_stroke.len(), MAX_STROKE_POINTS);
    assert!(state.pending_stroke.is_none() && state.player.defense.is_none());
    assert_eq!(state.player.chalk, INITIAL_CHALK);
    assert!(state.message.contains("point limit"));
}

#[test]
fn pause_and_encounter_end_interrupt_active_deposition_without_a_new_effect() {
    for command in [Command::SetPaused { paused: true }, Command::Concede] {
        let mut state = State {
            phase: Phase::Dueling,
            ..State::default()
        };
        execute(&mut state, chunk(0, &[Vec2::ZERO, Vec2::X * 0.1], false));
        let chalk = state.player.chalk;
        let events = state
            .decide(&Request {
                id: 100,
                expected_revision: state.revision,
                actor: if matches!(command, Command::SetPaused { .. }) {
                    Actor::System
                } else {
                    Actor::Player
                },
                command,
            })
            .unwrap();
        assert!(matches!(
            events[0],
            Event::StrokeClosed {
                reason: StrokeEnd::Interrupted,
                ..
            }
        ));
        for event in &events {
            state.apply(event);
        }
        assert_eq!(state.player.chalk, chalk);
        assert!(state.pending_stroke.is_none() && state.player.defense.is_none());
    }
}

#[test]
fn deliberate_contact_lift_completes_but_tracking_dropout_interrupts() {
    let surface = Surface::tabletop();
    let mut drawing = FingerDrawing::default();
    let mut sample = FingerSample {
        time_us: 1,
        frame_id: 1,
        position: game_core::Vec3::ZERO,
        tracked: true,
        engaged: true,
    };
    drawing.sample(sample, surface);
    sample.time_us += 10_000;
    sample.engaged = false;
    assert_eq!(drawing.sample(sample, surface), DrawingUpdate::Lifted);
    sample.time_us += 10_000;
    sample.engaged = true;
    drawing.sample(sample, surface);
    sample.time_us += 10_000;
    sample.tracked = false;
    assert_eq!(drawing.sample(sample, surface), DrawingUpdate::Interrupted);
}
