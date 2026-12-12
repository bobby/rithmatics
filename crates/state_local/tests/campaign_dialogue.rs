use game_core::{ai::*, dialogue::*, simulation::*};
use state_local::{LocalAuthority, StoreError};
fn queue(a: &mut LocalAuthority) -> AiJob {
    let memory = Box::new(a.rival_memory_summary());
    a.command(Actor::System, Command::QueueCampaignDialogue { memory })
        .unwrap();
    a.state().pending_ai.last().unwrap().clone()
}
fn result(job: &AiJob, output: ModelOutput) -> ModelResult {
    ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: Some("mock-contract".into()),
        model: "synthetic-no-inference".into(),
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        review_judgments: None,
        output,
    }
}
#[test]
fn pinned_memory_survives_rejection_revision_approval_checkpoint_reopen_and_duplicate_receipt() {
    let dir = std::env::temp_dir().join(format!(
        "rithmatics-campaign-dialogue-{}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    a.command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    let root = queue(&mut a);
    let pinned = root.campaign_memory().unwrap().clone();
    assert_eq!(root.prompt_version, CAMPAIGN_DIALOGUE_VERSION);
    let mut job = root;
    for round in 0..2 {
        let c = job.observation.dialogue_context.as_ref().unwrap();
        let draft = result(
            &job,
            ModelOutput::DialogueDraft {
                observation: c.facts[0].clone(),
                lesson: LessonId::DrawCircle,
                text: "Draw a closed circle around the near marker before we begin.".into(),
            },
        );
        a.command(Actor::System, Command::CompleteAi { result: draft })
            .unwrap();
        job = a.state().pending_ai[0].clone();
        assert_eq!(job.prompt_version, CAMPAIGN_REVIEW_VERSION);
        assert_eq!(job.campaign_memory(), Some(&pinned));
        assert!(a.state().dialogue_source.is_none());
        let assessment = result(
            &job,
            ModelOutput::DialogueAssessment {
                verdict: if round == 0 {
                    ReviewVerdict::Unclear
                } else {
                    ReviewVerdict::Supported
                },
                claim: job.proposal.as_ref().unwrap().text.clone(),
                assessment: "Synthetic approval; no semantic inference.".into(),
            },
        );
        let request = Request {
            id: a.next_command_id(),
            expected_revision: a.state().revision,
            actor: Actor::System,
            command: Command::CompleteAi { result: assessment },
        };
        let events = a.execute(request.clone()).unwrap();
        a.checkpoint().unwrap();
        a.verify_history().unwrap();
        let expected = a.state().clone();
        drop(a);
        a = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(a.state(), &expected);
        assert_eq!(a.execute(request).unwrap(), events);
        assert_eq!(a.state(), &expected);
        if round == 0 {
            job = a.state().pending_ai[0].clone();
            assert_eq!(job.prompt_version, CAMPAIGN_DIALOGUE_VERSION);
            assert_eq!(job.campaign_memory(), Some(&pinned));
        }
    }
    assert!(a.state().pending_ai.is_empty());
    let source = a.state().dialogue_source.as_ref().unwrap();
    assert_eq!(source.catalog_version, CAMPAIGN_CATALOG_VERSION);
    assert_eq!(
        source.evidence.as_ref().unwrap().accepted_memory.as_deref(),
        Some(&pinned)
    );
    // Old job construction still omits memory entirely.
    assert!(
        !serde_json::to_string(&a.state().dialogue_context_for(GROUNDED_DIALOGUE_VERSION))
            .unwrap()
            .contains("accepted_memory")
    );
    drop(a);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn canonical_history_check_rejects_forged_sources_and_human_scope_without_append() {
    let mut a = LocalAuthority::memory();
    let mut other = LocalAuthority::memory();
    other
        .command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    let revision = a.state().revision;
    let mut wrong = a.rival_memory_summary();
    wrong.history_event_count = 9;
    for memory in [wrong, other.rival_memory_summary()] {
        assert!(
            a.command(
                Actor::System,
                Command::QueueCampaignDialogue {
                    memory: Box::new(memory)
                }
            )
            .is_err()
        );
        assert_eq!(a.state().revision, revision);
        assert!(a.batches().is_empty());
    }
    let memory = Box::new(a.rival_memory_summary());
    assert!(matches!(
        a.command(Actor::Player, Command::QueueCampaignDialogue { memory }),
        Err(StoreError::Command(CommandError::Unauthorized))
    ));
    assert!(
        a.command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: CAMPAIGN_DIALOGUE_VERSION.into()
            }
        )
        .is_err()
    );
    a.command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    let mut forged = a.rival_memory_summary();
    forged.last_breach = Some(game_core::memory::Sourced {
        event_sequence: 0,
        value: BreachLesson {
            encounter: 1,
            player_won: true,
            breached_arc: 36,
        },
    });
    // State cannot establish all historical sources; the authority must reject this value.
    assert!(a.state().campaign_memory_consistent(&forged, true));
    let before = a.state().clone();
    assert!(
        a.command(
            Actor::System,
            Command::QueueCampaignDialogue {
                memory: Box::new(forged)
            }
        )
        .is_err()
    );
    assert_eq!(a.state(), &before);
}
#[test]
fn expired_or_changed_campaign_context_cannot_display_or_repeat_a_result() {
    let mut a = LocalAuthority::memory();
    let job = queue(&mut a);
    let c = job.observation.dialogue_context.as_ref().unwrap();
    let draft = result(
        &job,
        ModelOutput::DialogueDraft {
            observation: c.facts[0].clone(),
            lesson: LessonId::DrawCircle,
            text: "Draw a closed circle before beginning.".into(),
        },
    );
    a.command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    assert!(
        a.command(
            Actor::System,
            Command::CompleteAi {
                result: draft.clone()
            }
        )
        .is_err()
    );
    a.command(Actor::System, Command::ExpireAi { job_id: job.id })
        .unwrap();
    assert!(
        a.command(Actor::System, Command::CompleteAi { result: draft })
            .is_err()
    );
    assert!(a.state().dialogue_source.is_none());
}

#[test]
fn failed_persistence_does_not_publish_memory_or_reserve_a_second_root() {
    let directory = std::env::temp_dir().join(format!(
        "rithmatics-campaign-write-failure-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();
    let moved = directory.with_extension("moved");
    let path = directory.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    a.command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    let request = Request {
        id: a.next_command_id(),
        expected_revision: a.state().revision,
        actor: Actor::System,
        command: Command::QueueCampaignDialogue {
            memory: Box::new(a.rival_memory_summary()),
        },
    };
    let before = a.state().clone();
    let batches = a.batches().len();
    std::fs::rename(&directory, &moved).unwrap();
    assert!(a.execute(request.clone()).is_err());
    assert_eq!(a.state(), &before);
    assert_eq!(a.batches().len(), batches);
    std::fs::rename(&moved, &directory).unwrap();
    let accepted = a.execute(request.clone()).unwrap();
    assert_eq!(a.execute(request).unwrap(), accepted);
    assert_eq!(a.state().pending_ai.len(), 1);
    a.verify_history().unwrap();
    drop(a);
    std::fs::remove_dir_all(directory).unwrap();
}
