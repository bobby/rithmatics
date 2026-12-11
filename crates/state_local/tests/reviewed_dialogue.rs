use game_core::{ai::*, simulation::*};
use state_local::LocalAuthority;

fn reply(authority: &mut LocalAuthority, verdict: Option<ReviewVerdict>) -> (Request, Vec<Event>) {
    let job = &authority.state().pending_ai[0];
    let context = job.observation.dialogue_context.as_ref().unwrap();
    let result = ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "recorded-contract-fixture".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: match verdict {
            Some(verdict) => ModelOutput::DialogueReview { verdict },
            None => ModelOutput::DialogueDraft {
                observation: context.facts[0].clone(),
                lesson: context.lessons[0].id,
                text: "Draw a patient freehand circle.".into(),
            },
        },
    };
    let request = Request {
        id: authority.next_command_id(),
        expected_revision: authority.state().revision,
        actor: Actor::System,
        command: Command::CompleteAi { result },
    };
    let events = authority.execute(request.clone()).unwrap();
    (request, events)
}

#[test]
fn review_and_revision_followups_survive_checkpoint_and_duplicate_results() {
    let directory =
        std::env::temp_dir().join(format!("rithmatics-reviewed-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: REVIEWED_DIALOGUE_VERSION.into(),
            },
        )
        .unwrap();
    let (draft, effects) = reply(&mut authority, None);
    assert!(authority.state().dialogue_source.is_none());
    assert_eq!(
        authority.state().pending_ai[0].kind,
        JobKind::DialogueReview
    );
    authority.checkpoint().unwrap();
    let expected = authority.state().clone();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.execute(draft).unwrap(), effects);
    assert_eq!(authority.state(), &expected);
    reply(&mut authority, Some(ReviewVerdict::UnsupportedRule));
    assert_eq!(
        authority.state().pending_ai[0]
            .revision
            .as_ref()
            .unwrap()
            .verdict,
        ReviewVerdict::UnsupportedRule
    );
    authority.checkpoint().unwrap();
    let expected = authority.state().clone();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &expected);
    assert_eq!(authority.state().ai_slots_used(), 4);
    reply(&mut authority, None);
    reply(&mut authority, Some(ReviewVerdict::Supported));
    let expected = authority.state().clone();
    assert!(expected.dialogue.contains("patient freehand"));
    assert_eq!(expected.ai_jobs_requested, 4);
    assert!(expected.pending_ai.is_empty());
    authority.verify_history().unwrap();
    authority.checkpoint().unwrap();
    drop(authority);
    let restored = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(restored.state(), &expected);
    restored.verify_history().unwrap();
    drop(restored);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn atomic_probabilities_survive_checkpoint_replay_and_duplicate_completion() {
    for facts in [0.99, 0.009500000000000001] {
        let directory = std::env::temp_dir().join(format!(
            "rithmatics-atomic-{}-{}",
            std::process::id(),
            facts
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("history.json");
        let mut authority = LocalAuthority::open(&path).unwrap();
        authority
            .command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: CURRENT_REVIEWED_DIALOGUE_VERSION.into(),
                },
            )
            .unwrap();
        reply(&mut authority, None);
        let job = &authority.state().pending_ai[0];
        let scores = ReviewJudgments {
            policy: ATOMIC_REVIEW_POLICY.into(),
            facts,
            rules: 0.99,
            roles: 0.99,
            lesson: 0.99,
        };
        let result = ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "typed-fixture".into(),
            response_hash: "a".repeat(64),
            input_tokens: 1,
            output_tokens: 1,
            output: ModelOutput::DialogueAssessment {
                verdict: scores.verdict().unwrap(),
                claim: job.proposal.as_ref().unwrap().text.clone(),
                assessment: scores.assessment(),
            },
            review_judgments: Some(Box::new(scores)),
        };
        let request = Request {
            id: authority.next_command_id(),
            expected_revision: authority.state().revision,
            actor: Actor::System,
            command: Command::CompleteAi { result },
        };
        let effects = authority.execute(request.clone()).unwrap();
        let expected = authority.state().clone();
        assert_eq!(expected.dialogue_source.is_some(), facts >= 0.9);
        authority.checkpoint().unwrap();
        drop(authority);
        let mut authority = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(authority.execute(request).unwrap(), effects);
        assert_eq!(authority.state(), &expected);
        authority.verify_history().unwrap();
        assert!(authority.batches().iter().flat_map(|batch|&batch.events).any(|event|matches!(event,Event::AiCompleted {result} if result.review_judgments.is_some())));
        drop(authority);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
