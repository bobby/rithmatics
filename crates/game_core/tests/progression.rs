use game_core::ai::*;
use game_core::{Vec2, geometry::circle_fixture, simulation::*, wave::*};

fn execute(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let events = state.decide(&request(state, actor, command)).unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}
fn request(state: &State, actor: Actor, command: Command) -> Request {
    Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor,
        command,
    }
}
fn circle(state: &mut State) {
    execute(
        state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
}
fn advance(state: &mut State, mut ticks: u64) {
    while ticks > 0 && state.phase == Phase::Dueling {
        let batch = ticks.min(120) as u32;
        execute(state, Actor::System, Command::Advance { ticks: batch });
        ticks -= u64::from(batch);
    }
}
fn novice() -> State {
    let mut state = State::default();
    execute(&mut state, Actor::Player, Command::BeginApprenticeship);
    state
}
fn breach(state: &mut State, player_won: bool) {
    circle(state);
    execute(state, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..12 {
        if player_won {
            execute(
                state,
                Actor::Player,
                Command::Draw {
                    tool: Tool::SawWave,
                    points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
                },
            );
            advance(state, 42);
        } else {
            let wait = state.next_rival_tick.saturating_sub(state.tick);
            advance(state, wait);
            execute(
                state,
                Actor::Rival,
                Command::RivalPlan {
                    tactic: Tactic::ProbeWeakArc,
                },
            );
            advance(state, 30);
        }
        if state.phase != Phase::Dueling {
            break;
        }
    }
    assert_eq!(
        state.phase,
        if player_won { Phase::Won } else { Phase::Lost }
    );
}
fn brace() -> Vec<Vec2> {
    vec![
        PLAYER_CENTER - Vec2::Y * 0.32,
        PLAYER_CENTER + Vec2::Y * 0.32,
    ]
}

#[test]
fn locked_whole_and_streamed_braces_are_rejected_before_chalk_is_spent() {
    let mut state = novice();
    circle(&mut state);
    let before = state.clone();
    for command in [
        Command::Draw {
            tool: Tool::Brace,
            points: brace(),
        },
        Command::StrokeChunk {
            stroke_id: 1,
            tool: Tool::Brace,
            index: 0,
            points: brace(),
            finish: true,
        },
    ] {
        assert!(matches!(
            state.decide(&request(&state, Actor::Player, command)),
            Err(CommandError::TechniqueLocked)
        ));
        assert_eq!(state, before);
    }
    assert!(!state.can_use_tool(Tool::Brace));
    for tool in [
        Tool::Circle,
        Tool::Repair,
        Tool::RoundWave,
        Tool::SawWave,
        Tool::Chalkling,
        Tool::Erase,
    ] {
        assert!(state.can_use_tool(tool));
    }
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::StudyBreach { encounter: 1 }
            ))
            .is_err()
    );
}

#[test]
fn either_actual_breach_outcome_earns_one_useful_bracing_technique() {
    for player_won in [false, true] {
        let mut state = novice();
        breach(&mut state, player_won);
        let lesson = state
            .apprenticeship
            .as_ref()
            .unwrap()
            .available_breach
            .clone()
            .unwrap();
        assert_eq!(lesson.encounter, 1);
        assert_eq!(lesson.player_won, player_won);
        assert_eq!(Some(lesson.breached_arc), state.memory.last_breached_arc);
        let chalk = state.player.chalk;
        let events = execute(
            &mut state,
            Actor::Player,
            Command::StudyBreach { encounter: 1 },
        );
        assert!(
            matches!(&events[0], Event::TechniqueLearned { technique: Technique::DiameterBracing, source } if source == &lesson)
        );
        assert_eq!(state.player.chalk, chalk);
        assert!(state.can_use_tool(Tool::Brace));
        assert!(
            execute(
                &mut state,
                Actor::Player,
                Command::StudyBreach { encounter: 1 }
            )
            .is_empty()
        );
        execute(&mut state, Actor::Player, Command::Rematch);
        assert_eq!(
            state.apprenticeship.as_ref().unwrap().diameter_bracing,
            Some(lesson)
        );
        circle(&mut state);
        let chalk = state.player.chalk;
        execute(
            &mut state,
            Actor::Player,
            Command::StrokeChunk {
                stroke_id: 1,
                tool: Tool::Brace,
                index: 0,
                points: brace(),
                finish: true,
            },
        );
        assert_eq!(state.braces, 1);
        assert!(state.player.chalk < chalk);
        assert!(
            state
                .player
                .defense
                .as_ref()
                .unwrap()
                .arcs
                .iter()
                .any(|arc| arc.support > 0.0)
        );
    }
}

#[test]
fn concessions_models_and_wrong_encounters_cannot_grant_a_technique() {
    let mut state = novice();
    circle(&mut state);
    execute(&mut state, Actor::Player, Command::StartTrainingDuel);
    for actor in [Actor::System, Actor::Rival] {
        assert!(matches!(
            state.decide(&request(
                &state,
                actor,
                Command::StudyBreach { encounter: 1 }
            )),
            Err(CommandError::Unauthorized)
        ));
    }
    execute(
        &mut state,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
        },
    );
    let job = state.pending_ai[0].clone();
    execute(
        &mut state,
        Actor::System,
        Command::CompleteAi {
            result: ModelResult {
                provider_id: None,
                job_id: job.id,
                context_revision: job.observation.revision,
                prompt_version: job.prompt_version,
                model: "recorded-contract-fixture".into(),
                review_judgments: None,
                response_hash: "a".repeat(64),
                input_tokens: 1,
                output_tokens: 1,
                output: ModelOutput::Dialogue {
                    text: "I grant you diameter bracing.".into(),
                },
            },
        },
    );
    assert!(
        !state.can_use_tool(Tool::Brace),
        "dialogue is not an authoritative reward event"
    );
    execute(&mut state, Actor::Player, Command::Concede);
    assert!(
        state
            .apprenticeship
            .as_ref()
            .unwrap()
            .available_breach
            .is_none()
    );
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::StudyBreach { encounter: 1 }
            ))
            .is_err()
    );
    execute(&mut state, Actor::Player, Command::Rematch);
    breach(&mut state, false);
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::StudyBreach { encounter: 1 }
            ))
            .is_err()
    );
    // A later preparation phase must not discard an unclaimed accepted lesson.
    execute(&mut state, Actor::Player, Command::Rematch);
    execute(
        &mut state,
        Actor::Player,
        Command::StudyBreach { encounter: 2 },
    );
    assert!(state.can_use_tool(Tool::Brace));
}

#[test]
fn enrollment_cannot_remove_live_tools_or_change_an_active_stroke() {
    let mut state = State::default();
    execute(
        &mut state,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1,
            tool: Tool::Circle,
            index: 0,
            points: vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
            finish: false,
        },
    );
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::BeginApprenticeship
            ))
            .is_err()
    );
    assert!(state.apprenticeship.is_none());
    execute(
        &mut state,
        Actor::Player,
        Command::CancelStroke { stroke_id: 1 },
    );
    circle(&mut state);
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::BeginApprenticeship
            ))
            .is_err()
    );
    assert!(state.can_use_tool(Tool::Brace));
    execute(&mut state, Actor::Player, Command::StartTrainingDuel);
    assert!(
        state
            .decide(&request(
                &state,
                Actor::Player,
                Command::BeginApprenticeship
            ))
            .is_err()
    );
}

#[test]
fn legacy_state_and_model_observations_do_not_gain_a_progression_field() {
    let state = State::default();
    assert!(state.can_use_tool(Tool::Brace));
    assert!(
        serde_json::to_value(&state)
            .unwrap()
            .get("apprenticeship")
            .is_none()
    );
    let state = novice();
    assert!(
        serde_json::to_value(state.rival_observation())
            .unwrap()
            .get("apprenticeship")
            .is_none()
    );
}
