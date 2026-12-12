use game_core::{Vec2, ai::*, dialogue::*, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;

#[test]
fn checkpointed_pending_and_approved_evidence_reopen_and_duplicate_receipts_match() {
    let directory = std::env::temp_dir().join(format!(
        "rithmatics-dialogue-evidence-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    for command in [
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
        Command::Draw {
            tool: Tool::Brace,
            points: vec![
                PLAYER_CENTER - Vec2::Y * 0.32,
                PLAYER_CENTER + Vec2::Y * 0.32,
            ],
        },
    ] {
        a.command(Actor::Player, command).unwrap();
    }
    a.command(
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: EVIDENCE_DIALOGUE_VERSION.into(),
        },
    )
    .unwrap();
    let expected = a.state().clone();
    a.checkpoint().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(*a.state(), expected);
    let job = a.state().pending_ai[0].clone();
    let context = job.observation.dialogue_context.as_ref().unwrap();
    let result = ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: Some("synthetic-contract".into()),
        model: "fixture-no-provider".into(),
        response_hash: "a".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        review_judgments: None,
        output: ModelOutput::DialogueDraft {
            observation: context.facts[0].clone(),
            lesson: LessonId::DiameterBracing,
            text: "Draw a diameter through the center to support the endpoint arcs.".into(),
        },
    };
    a.command(Actor::System, Command::CompleteAi { result })
        .unwrap();
    let review = a.state().pending_ai[0].clone();
    assert_eq!(review.prompt_version, EVIDENCE_REVIEW_VERSION);
    let result = ModelResult {
        job_id: review.id,
        context_revision: review.observation.revision,
        prompt_version: review.prompt_version.clone(),
        provider_id: Some("synthetic-review".into()),
        model: "fixture-no-provider".into(),
        response_hash: "b".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        review_judgments: None,
        output: ModelOutput::DialogueAssessment {
            verdict: ReviewVerdict::Supported,
            claim: review.proposal.as_ref().unwrap().text.clone(),
            assessment: "Synthetic contract approval, not semantic inference.".into(),
        },
    };
    let request = Request {
        id: a.next_command_id(),
        expected_revision: a.state().revision,
        actor: Actor::System,
        command: Command::CompleteAi { result },
    };
    let events = a.execute(request.clone()).unwrap();
    let expected = a.state().clone();
    assert_eq!(
        expected.dialogue_source.as_ref().unwrap().evidence,
        context.evidence
    );
    a.checkpoint().unwrap();
    a.verify_history().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(*a.state(), expected);
    assert_eq!(a.execute(request).unwrap(), events);
    assert_eq!(*a.state(), expected);
    a.verify_history().unwrap();
    drop(a);
    std::fs::remove_dir_all(directory).unwrap();
}
