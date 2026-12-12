use game_core::{
    Vec2, ai::*, binding::BindingPattern, dialogue::*, geometry::*, simulation::*, wave::*,
};

fn act(s: &mut State, actor: Actor, command: Command) {
    let events = s
        .decide(&Request {
            id: s.revision + 1,
            expected_revision: s.revision,
            actor,
            command,
        })
        .unwrap();
    for e in events {
        s.apply(&e);
    }
}
fn draw(s: &mut State, tool: Tool, points: Vec<Vec2>) {
    act(s, Actor::Player, Command::Draw { tool, points });
}
fn ward(s: &mut State) {
    draw(
        s,
        Tool::CircleSimpleV1,
        circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    );
}
fn brace(s: &mut State, angle: f32) {
    let axis = Vec2::new(angle.cos(), angle.sin()) * 0.32;
    draw(
        s,
        Tool::Brace,
        vec![PLAYER_CENTER - axis, PLAYER_CENTER + axis],
    );
}
fn evidence(s: &State) -> DialogueEvidence {
    s.dialogue_context_for(EVIDENCE_DIALOGUE_VERSION)
        .evidence
        .unwrap()
}
fn result(job: &AiJob, output: ModelOutput) -> ModelResult {
    ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: Some("synthetic-contract".into()),
        model: "fixture-no-inference".into(),
        response_hash: "a".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        review_judgments: None,
        output,
    }
}
fn queue(s: &mut State) -> AiJob {
    act(
        s,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: EVIDENCE_DIALOGUE_VERSION.into(),
        },
    );
    s.pending_ai.last().unwrap().clone()
}
fn draft(job: &AiJob) -> ModelResult {
    let c = job.observation.dialogue_context.as_ref().unwrap();
    result(job,ModelOutput::DialogueDraft {observation:c.facts[0].clone(),lesson:LessonId::DiameterBracing,text:"Draw a straight diameter through your circle's center to support its endpoint arcs.".into()})
}

#[test]
fn support_evidence_tracks_actual_rotated_arcs_erasure_and_empty_wards() {
    for angle in [0.21_f32, 1.11, 2.0] {
        let mut s = State::default();
        assert!(evidence(&s).player_circle.is_none());
        ward(&mut s);
        assert!(
            evidence(&s)
                .player_circle
                .unwrap()
                .supported_arc_ids
                .is_empty()
        );
        brace(&mut s, angle);
        let c = evidence(&s).player_circle.unwrap();
        let first = (angle / std::f32::consts::TAU * ARC_COUNT as f32) as usize;
        assert_eq!(
            c.supported_arc_ids,
            vec![
                first - 1,
                first,
                first + 1,
                first + ARC_COUNT / 2 - 1,
                first + ARC_COUNT / 2,
                first + ARC_COUNT / 2 + 1
            ]
        );
        assert_eq!((c.owner, c.arc_count), (Actor::Player, ARC_COUNT));
        draw(
            &mut s,
            Tool::Erase,
            vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
        );
        assert!(evidence(&s).player_circle.is_none());
        ward(&mut s);
        assert!(
            evidence(&s)
                .player_circle
                .unwrap()
                .supported_arc_ids
                .is_empty()
        );
    }
}

#[test]
fn source_layouts_never_turn_guides_into_construction_support() {
    for pattern in BindingPattern::ALL {
        let mut s = State::default();
        act(
            &mut s,
            Actor::Player,
            Command::SelectBindingPatternV1 {
                pattern: Some(pattern),
            },
        );
        ward(&mut s);
        let c = s.dialogue_context_for(EVIDENCE_DIALOGUE_VERSION);
        assert_eq!(c.catalog_version, EVIDENCE_CATALOG_VERSION);
        assert!(
            !c.evidence
                .as_ref()
                .unwrap()
                .player_progression
                .diameter_bracing_tool_available
        );
        assert!(
            c.evidence
                .unwrap()
                .player_circle
                .unwrap()
                .supported_arc_ids
                .is_empty()
        );
        assert!(
            c.review_invariants
                .iter()
                .any(|r| r.contains("implicit 2/4/6"))
        );
        assert!(c.lessons.iter().all(|l| l.id != LessonId::DiameterBracing));
    }
}

#[test]
fn player_study_source_is_distinct_from_legacy_access_and_survives_rematch() {
    let mut s = State::default();
    assert_eq!(
        evidence(&s).player_progression.diameter_bracing,
        BracingAccess::UnrestrictedLegacy
    );
    act(&mut s, Actor::Player, Command::BeginApprenticeship);
    assert_eq!(
        evidence(&s).player_progression.diameter_bracing,
        BracingAccess::Locked
    );
    ward(&mut s);
    act(&mut s, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..10 {
        draw(
            &mut s,
            Tool::SawWave,
            wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
        );
        act(&mut s, Actor::System, Command::Advance { ticks: 42 });
        if s.phase == Phase::Won {
            break;
        }
    }
    assert_eq!(s.phase, Phase::Won);
    assert_eq!(
        evidence(&s).player_progression.diameter_bracing,
        BracingAccess::Locked
    );
    act(&mut s, Actor::Player, Command::StudyBreach { encounter: 1 });
    let learned = evidence(&s).player_progression;
    assert_eq!(learned.owner, Actor::Player);
    assert!(matches!(
        learned.diameter_bracing,
        BracingAccess::Learned(BreachLesson {
            encounter: 1,
            player_won: true,
            ..
        })
    ));
    act(&mut s, Actor::Player, Command::Rematch);
    assert_eq!(evidence(&s).player_progression, learned);
}

#[test]
fn evidence_stays_pinned_through_rejection_revision_and_approved_source_projection() {
    let mut s = State::default();
    ward(&mut s);
    brace(&mut s, 0.21);
    let initial = queue(&mut s);
    let expected = evidence(&s);
    act(
        &mut s,
        Actor::System,
        Command::CompleteAi {
            result: draft(&initial),
        },
    );
    let review = s.pending_ai[0].clone();
    assert_eq!(review.prompt_version, EVIDENCE_REVIEW_VERSION);
    assert_eq!(
        review
            .observation
            .dialogue_context
            .as_ref()
            .unwrap()
            .evidence
            .as_ref(),
        Some(&expected)
    );
    let rejected = result(
        &review,
        ModelOutput::DialogueAssessment {
            verdict: ReviewVerdict::UnsupportedFact,
            claim: review.proposal.as_ref().unwrap().text.clone(),
            assessment: "Synthetic revision-path fixture, not a model judgment.".into(),
        },
    );
    act(
        &mut s,
        Actor::System,
        Command::CompleteAi { result: rejected },
    );
    let revision = s.pending_ai[0].clone();
    assert_eq!(revision.prompt_version, EVIDENCE_DIALOGUE_VERSION);
    assert!(revision.revision.is_some());
    act(
        &mut s,
        Actor::System,
        Command::CompleteAi {
            result: draft(&revision),
        },
    );
    let review = s.pending_ai[0].clone();
    let approved = result(
        &review,
        ModelOutput::DialogueAssessment {
            verdict: ReviewVerdict::Supported,
            claim: review.proposal.as_ref().unwrap().text.clone(),
            assessment: "Synthetic plumbing approval; no semantic-quality claim.".into(),
        },
    );
    act(
        &mut s,
        Actor::System,
        Command::CompleteAi { result: approved },
    );
    assert!(s.pending_ai.is_empty());
    let source = s.dialogue_source.unwrap();
    assert_eq!(source.catalog_version, EVIDENCE_CATALOG_VERSION);
    assert_eq!(source.evidence, Some(expected));
}

#[test]
fn same_brace_count_with_different_supported_arcs_rejects_stale_results() {
    let mut s = State::default();
    ward(&mut s);
    brace(&mut s, 0.21);
    let old_legacy = s.reviewed_dialogue_context();
    let job = queue(&mut s);
    let response = draft(&job);
    draw(
        &mut s,
        Tool::Erase,
        vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
    );
    ward(&mut s);
    brace(&mut s, 1.11);
    assert_eq!(old_legacy, s.reviewed_dialogue_context());
    assert_ne!(
        job.observation.dialogue_context.as_ref().unwrap().evidence,
        Some(evidence(&s))
    );
    assert!(matches!(
        s.decide(&Request {
            id: s.revision + 1,
            expected_revision: s.revision,
            actor: Actor::System,
            command: Command::CompleteAi { result: response },
        }),
        Err(CommandError::Stale)
    ));
}

#[test]
fn old_catalogues_omit_evidence_and_new_jobs_cannot_lose_it() {
    let mut s = State::default();
    ward(&mut s);
    assert!(
        serde_json::to_value(s.reviewed_dialogue_context())
            .unwrap()
            .get("evidence")
            .is_none()
    );
    let mut job = queue(&mut s);
    let response = draft(&job);
    assert!(response.valid_for(&job));
    job.observation.dialogue_context.as_mut().unwrap().evidence = None;
    assert!(!response.valid_for(&job));
}
