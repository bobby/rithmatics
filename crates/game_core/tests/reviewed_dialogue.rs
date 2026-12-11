use game_core::{ai::*, geometry::circle_fixture, simulation::*};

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
fn queue(state: &mut State) {
    run(
        state,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: REVIEWED_DIALOGUE_VERSION.into(),
        },
    );
}
fn result(job: &AiJob, verdict: Option<ReviewVerdict>) -> ModelResult {
    let context = job.observation.dialogue_context.as_ref().unwrap();
    let output = match verdict {
        Some(verdict) if evidenced_review(&job.prompt_version) => ModelOutput::DialogueAssessment {
            verdict,
            claim: job.proposal.as_ref().unwrap().text.clone(),
            assessment: "Fixture assessment against the selected rule.".into(),
        },
        Some(verdict) => ModelOutput::DialogueReview { verdict },
        None => ModelOutput::DialogueDraft {
            observation: context.facts[0].clone(),
            lesson: context.lessons[0].id,
            text: "Draw your circle with a steady hand; patience pays in chalk.".into(),
        },
    };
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
        output,
    }
}
fn complete(state: &mut State, verdict: Option<ReviewVerdict>) -> ModelResult {
    let result = result(&state.pending_ai[0], verdict);
    run(
        state,
        Actor::System,
        Command::CompleteAi {
            result: result.clone(),
        },
    );
    result
}

#[test]
fn only_a_supported_review_can_make_the_generated_prose_visible() {
    let mut state = State::default();
    queue(&mut state);
    assert_eq!(state.ai_slots_used(), 4);
    complete(&mut state, None);
    assert_eq!(state.pending_ai[0].kind, JobKind::DialogueReview);
    assert!(!state.dialogue.contains("patience pays"));
    assert!(state.dialogue_source.is_none());
    assert_eq!(state.ai_slots_used(), 4);
    complete(&mut state, Some(ReviewVerdict::Supported));
    assert!(state.pending_ai.is_empty());
    assert!(state.dialogue.contains("patience pays"));
    assert_eq!(
        state.dialogue_source.as_ref().unwrap().catalog_version,
        "demo-lessons-v2"
    );
    assert_eq!(state.ai_jobs_requested, 2);
    assert_eq!(state.ai_slots_used(), 2);
}

#[test]
fn rejection_gets_one_revision_then_stops_without_displaying_a_rejected_draft() {
    let mut state = State::default();
    queue(&mut state);
    complete(&mut state, None);
    complete(&mut state, Some(ReviewVerdict::UnsupportedRule));
    let revision = state.pending_ai[0].revision.as_ref().unwrap();
    assert_eq!(revision.proposal.revision, 0);
    assert_eq!(revision.verdict, ReviewVerdict::UnsupportedRule);
    assert_eq!(state.ai_slots_used(), 4);
    assert!(!state.dialogue.contains("patience pays"));
    complete(&mut state, None);
    assert_eq!(state.pending_ai[0].proposal.as_ref().unwrap().revision, 1);
    let last = complete(&mut state, Some(ReviewVerdict::Unclear));
    assert!(state.pending_ai.is_empty());
    assert!(state.dialogue_source.is_none());
    assert!(!state.dialogue.contains("patience pays"));
    assert_eq!(state.ai_jobs_requested, 4);
    assert!(
        state
            .decide(&request(
                &state,
                Actor::System,
                Command::CompleteAi { result: last }
            ))
            .is_err()
    );
}

#[test]
fn followup_capacity_is_reserved_and_combat_can_fall_back_at_the_budget_boundary() {
    let mut state = State::default();
    for _ in 0..12 {
        run(
            &mut state,
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: CURRENT_PROMPT_VERSION.into(),
            },
        );
        let id = state.pending_ai[0].id;
        run(&mut state, Actor::System, Command::ExpireAi { job_id: id });
    }
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    run(&mut state, Actor::Player, Command::StartTrainingDuel);
    queue(&mut state);
    assert_eq!(state.ai_slots_used(), 16);
    assert!(next_rival_command(&state, true).is_none());
    run(&mut state, Actor::System, Command::Advance { ticks: 120 });
    run(&mut state, Actor::System, Command::Advance { ticks: 60 });
    assert!(matches!(
        next_rival_command(&state, true),
        Some((Actor::Rival, Command::RivalPlan { .. }))
    ));
    complete(&mut state, None);
    complete(&mut state, Some(ReviewVerdict::UnsupportedRule));
    complete(&mut state, None);
    complete(&mut state, Some(ReviewVerdict::Supported));
    assert_eq!(state.ai_jobs_requested, 16);
    assert!(
        state
            .decide(&request(
                &state,
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: REVIEWED_DIALOGUE_VERSION.into()
                }
            ))
            .is_err()
    );
}

#[test]
fn a_stale_review_or_unreviewed_legacy_output_cannot_bypass_acceptance() {
    let mut state = State::default();
    queue(&mut state);
    let mut bypass = result(&state.pending_ai[0], None);
    bypass.output = ModelOutput::Dialogue {
        text: "Unchecked text".into(),
    };
    assert!(
        state
            .decide(&request(
                &state,
                Actor::System,
                Command::CompleteAi { result: bypass }
            ))
            .is_err()
    );
    complete(&mut state, None);
    let stale = result(&state.pending_ai[0], Some(ReviewVerdict::Supported));
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    assert!(matches!(
        state.decide(&request(
            &state,
            Actor::System,
            Command::CompleteAi { result: stale }
        )),
        Err(CommandError::Stale)
    ));
    assert!(state.dialogue_source.is_none());
}

#[test]
fn evidenced_reviews_bind_the_full_supported_claim_and_feed_one_revision() {
    for (generation, review) in [
        (PERSPECTIVE_DIALOGUE_VERSION, PERSPECTIVE_REVIEW_VERSION),
        (
            CURRENT_REVIEWED_DIALOGUE_VERSION,
            CURRENT_DIALOGUE_REVIEW_VERSION,
        ),
        (
            FOCUSED_REVIEWED_DIALOGUE_VERSION,
            FOCUSED_DIALOGUE_REVIEW_VERSION,
        ),
    ] {
        let mut state = State::default();
        run(
            &mut state,
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: generation.into(),
            },
        );
        complete(&mut state, None);
        let job = &state.pending_ai[0];
        assert_eq!(job.prompt_version, review);
        let mut partial = result(job, Some(ReviewVerdict::Supported));
        if let ModelOutput::DialogueAssessment { claim, .. } = &mut partial.output {
            *claim = "Draw".into();
        }
        assert!(
            !partial.valid_for(job),
            "Supported must quote the entire proposal, not just a true fragment"
        );
        complete(&mut state, Some(ReviewVerdict::UnsupportedRule));
        let revision = state.pending_ai[0].revision.as_ref().unwrap();
        assert!(
            revision
                .assessment
                .as_ref()
                .unwrap()
                .contains("Fixture assessment")
        );
        assert_eq!(state.pending_ai[0].prompt_version, generation);
        complete(&mut state, None);
        complete(&mut state, Some(ReviewVerdict::Supported));
        assert!(state.dialogue_source.is_some());
        assert!(state.pending_ai.is_empty());
        assert_eq!(state.ai_jobs_requested, 4);
    }
}
