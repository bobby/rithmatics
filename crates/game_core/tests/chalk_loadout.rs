use game_core::{Vec2, chalk::*, geometry::circle_fixture, simulation::*};

fn run(state: &mut State, actor: Actor, command: Command) {
    let request = Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor,
        command,
    };
    for event in state.decide(&request).unwrap() {
        state.apply(&event);
    }
}
fn select(state: &mut State, index: usize) {
    run(
        state,
        Actor::Player,
        Command::SelectTrainingLoadout {
            loadout: TrainingLoadout::PRESETS[index],
        },
    );
}

#[test]
fn selected_supply_bounds_exhaustion_refill_and_rematch_without_changing_hp_or_rival() {
    let mut state = State::default();
    select(&mut state, 2);
    assert_eq!(state.player.chalk, 5_000);
    run(
        &mut state,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1,
            tool: Tool::Circle,
            index: 0,
            points: vec![Vec2::ZERO, Vec2::new(3.0, 0.0)],
            finish: false,
        },
    );
    assert_eq!(state.player.chalk, 2_000);
    run(
        &mut state,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1,
            tool: Tool::Circle,
            index: 1,
            points: vec![Vec2::new(-3.0, 0.0)],
            finish: true,
        },
    );
    assert_eq!(state.player.chalk, 0);
    assert!(state.pending_stroke.is_none() && state.player.defense.is_none());
    assert_eq!(state.last_stroke.last().unwrap(), &Vec2::new(1.0, 0.0));
    assert_eq!(state.player.vitality, 100);
    assert_eq!(state.rival.chalk, INITIAL_CHALK);
    let paid_mark = state.last_stroke.clone();
    run(&mut state, Actor::Player, Command::Refill);
    assert_eq!(state.player.chalk, 5_000);
    assert_eq!(state.last_stroke, paid_mark);
    run(&mut state, Actor::Player, Command::Rematch);
    assert_eq!(state.training_loadout, Some(TrainingLoadout::PRESETS[2]));
    assert_eq!(state.player.chalk, 5_000);
    assert!(state.last_stroke.is_empty() && state.can_select_loadout());
    select(&mut state, 0);
    assert_eq!(state.player.chalk, INITIAL_CHALK);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
        },
    );
    let remaining = state.player.chalk;
    run(&mut state, Actor::Player, Command::StartTrainingDuel);
    assert_eq!(
        state.player.chalk, remaining,
        "starting combat must not refund defense drawing"
    );
}

#[test]
fn supply_selection_cannot_bypass_actors_phase_or_previous_deposition() {
    let mut state = State::default();
    let command = Command::SelectTrainingLoadout {
        loadout: TrainingLoadout::PRESETS[1],
    };
    for actor in [Actor::System, Actor::Rival] {
        assert!(matches!(
            state.decide(&Request {
                id: 1,
                expected_revision: 0,
                actor,
                command: command.clone()
            }),
            Err(CommandError::Unauthorized)
        ));
    }
    select(&mut state, 1);
    let repeated = Request {
        id: 3,
        expected_revision: state.revision,
        actor: Actor::Player,
        command: command.clone(),
    };
    assert!(state.decide(&repeated).unwrap().is_empty());
    run(
        &mut state,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1,
            tool: Tool::Circle,
            index: 0,
            points: vec![Vec2::ZERO, Vec2::new(0.1, 0.0)],
            finish: false,
        },
    );
    for cancel in [false, true] {
        if cancel {
            run(
                &mut state,
                Actor::Player,
                Command::CancelStroke { stroke_id: 1 },
            );
        }
        let before = state.clone();
        assert!(
            state
                .decide(&Request {
                    id: state.revision + 1,
                    expected_revision: state.revision,
                    actor: Actor::Player,
                    command: command.clone()
                })
                .is_err()
        );
        assert_eq!(state, before);
    }
    run(&mut state, Actor::Player, Command::Rematch);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
        },
    );
    run(&mut state, Actor::Player, Command::StartTrainingDuel);
    let before = state.clone();
    assert!(matches!(
        state.decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor: Actor::Player,
            command
        }),
        Err(CommandError::WrongPhase)
    ));
    assert_eq!(state, before);
}

#[test]
fn closed_formulation_schema_rejects_unknown_buffs_and_legacy_state_stays_unenrolled() {
    for text in [
        r#"{"formulation":"DurableV1","supply":"Ample"}"#,
        r#"{"formulation":"OrdinaryV1","supply":99999999}"#,
        r#"{"formulation":"OrdinaryV1","supply":"Ample","damage_bonus":999}"#,
    ] {
        assert!(serde_json::from_str::<TrainingLoadout>(text).is_err());
    }
    let mut state = State::default();
    let encoded = serde_json::to_string(&state).unwrap();
    assert!(!encoded.contains("training_loadout"));
    let restored: State = serde_json::from_str(&encoded).unwrap();
    assert_eq!(restored, state);
    state.player.chalk = 1;
    run(&mut state, Actor::Player, Command::Refill);
    assert_eq!(state.player.chalk, INITIAL_CHALK);
    assert_eq!(state.training_loadout, None);
}
