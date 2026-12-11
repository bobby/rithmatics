use game_core::{
    Vec2, ai::*, chalkling::ScoutSketch, dialogue::*, geometry::circle_fixture, simulation::*,
};

fn run(state: &mut State, actor: Actor, command: Command) {
    for event in state.decide(&request(state, actor, command)).unwrap() {
        state.apply(&event);
    }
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
    run(
        state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
}
fn queue(state: &mut State) -> AiJob {
    run(
        state,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: GUIDED_DIALOGUE_VERSION.into(),
        },
    );
    state.pending_ai[0].clone()
}
fn result(job: &AiJob) -> ModelResult {
    let context = job.observation.dialogue_context.as_ref().unwrap();
    ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "recorded-contract-fixture".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: ModelOutput::GuidedDialogue {
            observation: context.facts[0].clone(),
            lesson: context.lessons[0].id,
            text: "Take your time; a careful circle is worth studying.".into(),
        },
    }
}

#[test]
fn teaching_choices_follow_circle_training_and_guard_capabilities() {
    let mut state = State::default();
    run(&mut state, Actor::Player, Command::BeginApprenticeship);
    let context = state.dialogue_context();
    assert!(context.facts.contains(&"You have no active circle.".into()));
    assert_eq!(
        context
            .lessons
            .iter()
            .map(|lesson| lesson.id)
            .collect::<Vec<_>>(),
        vec![LessonId::DrawCircle]
    );
    circle(&mut state);
    assert!(
        !state
            .dialogue_context()
            .lessons
            .iter()
            .any(|lesson| matches!(lesson.id, LessonId::DiameterBracing | LessonId::BindGuard))
    );
    let mut state = State::default();
    circle(&mut state);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Brace,
            points: vec![
                PLAYER_CENTER - Vec2::Y * 0.32,
                PLAYER_CENTER + Vec2::Y * 0.32,
            ],
        },
    );
    assert!(
        state
            .dialogue_context()
            .lessons
            .iter()
            .any(|lesson| lesson.id == LessonId::BindGuard)
    );
    for center in [
        PLAYER_CENTER - Vec2::Y * 0.32,
        PLAYER_CENTER + Vec2::Y * 0.32,
    ] {
        run(
            &mut state,
            Actor::Player,
            Command::Draw {
                tool: Tool::Chalkling,
                points: ScoutSketch::diamond(center)
                    .outline
                    .iter()
                    .map(|point| *point + center)
                    .collect(),
            },
        );
    }
    assert!(
        !state
            .dialogue_context()
            .lessons
            .iter()
            .any(|lesson| lesson.id == LessonId::BindGuard)
    );
    for _ in 0..4 {
        run(
            &mut state,
            Actor::Player,
            Command::Draw {
                tool: Tool::Chalkling,
                points: ScoutSketch::diamond(PLAYER_CENTER)
                    .outline
                    .iter()
                    .map(|point| *point + PLAYER_CENTER)
                    .collect(),
            },
        );
    }
    assert_eq!(state.chalklings.len(), 6);
    assert!(
        !state
            .dialogue_context()
            .lessons
            .iter()
            .any(|lesson| lesson.id == LessonId::MakeScout)
    );
}

#[test]
fn erased_braces_do_not_become_facts_about_a_replacement_circle() {
    let mut state = State::default();
    circle(&mut state);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Brace,
            points: vec![
                PLAYER_CENTER - Vec2::Y * 0.32,
                PLAYER_CENTER + Vec2::Y * 0.32,
            ],
        },
    );
    assert!(
        state
            .dialogue_context()
            .facts
            .contains(&"You have 1 visible diameter braces.".into())
    );
    let job = queue(&mut state);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Erase,
            points: vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.01],
        },
    );
    circle(&mut state);
    assert_eq!(
        state.rival_observation().visible_braces,
        1,
        "legacy counter stays replay-compatible"
    );
    let context = state.dialogue_context();
    assert!(
        context
            .facts
            .contains(&"You have 0 visible diameter braces.".into())
    );
    assert!(
        !context
            .lessons
            .iter()
            .any(|lesson| lesson.id == LessonId::BindGuard)
    );
    assert!(matches!(
        state.decide(&request(
            &state,
            Actor::System,
            Command::CompleteAi {
                result: result(&job)
            }
        )),
        Err(CommandError::Stale)
    ));
}

#[test]
fn typed_sources_reject_invented_facts_unavailable_lessons_and_legacy_output_shapes() {
    let mut state = State::default();
    let job = queue(&mut state);
    let valid = result(&job);
    assert!(valid.valid_for(&job));
    for output in [
        ModelOutput::GuidedDialogue {
            observation: "You have won 99 duels.".into(),
            lesson: LessonId::DrawCircle,
            text: "A lesson".into(),
        },
        ModelOutput::GuidedDialogue {
            observation: job.observation.dialogue_context.as_ref().unwrap().facts[0].clone(),
            lesson: LessonId::StudyBreach,
            text: "A lesson".into(),
        },
        ModelOutput::Dialogue {
            text: "I grant you a new ability.".into(),
        },
    ] {
        let bad = ModelResult {
            output,
            ..valid.clone()
        };
        assert!(!bad.valid_for(&job));
        assert!(
            state
                .decide(&request(
                    &state,
                    Actor::System,
                    Command::CompleteAi { result: bad }
                ))
                .is_err()
        );
    }
    let mut wrong_catalog = job.clone();
    wrong_catalog
        .observation
        .dialogue_context
        .as_mut()
        .unwrap()
        .catalog_version = "unknown".into();
    assert!(!valid.valid_for(&wrong_catalog));
    assert!(
        state
            .decide(&request(
                &state,
                Actor::System,
                Command::QueueTactic {
                    due_tick: 180,
                    prompt_version: GUIDED_DIALOGUE_VERSION.into()
                }
            ))
            .is_err()
    );
}

#[test]
fn a_changed_teaching_context_is_stale_but_clock_progress_alone_is_not() {
    let mut state = State::default();
    let job = queue(&mut state);
    circle(&mut state);
    let before = state.clone();
    assert!(matches!(
        state.decide(&request(
            &state,
            Actor::System,
            Command::CompleteAi {
                result: result(&job)
            }
        )),
        Err(CommandError::Stale)
    ));
    assert_eq!(state, before);
    run(
        &mut state,
        Actor::System,
        Command::ExpireAi { job_id: job.id },
    );
    run(&mut state, Actor::Player, Command::StartTrainingDuel);
    let job = queue(&mut state);
    run(&mut state, Actor::System, Command::Advance { ticks: 1 });
    run(
        &mut state,
        Actor::System,
        Command::CompleteAi {
            result: result(&job),
        },
    );
    assert_eq!(
        state.dialogue_source.as_ref().unwrap().lesson.id,
        LessonId::AimWave
    );
    let job = queue(&mut state);
    run(
        &mut state,
        Actor::System,
        Command::ExpireAi { job_id: job.id },
    );
    assert!(state.dialogue_source.is_none());
}
