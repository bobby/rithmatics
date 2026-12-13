use game_core::{
    ai::*, conversation::*, dialogue::*, geometry::circle_fixture, simulation::*, wave::*,
};
use state_local::{LocalAuthority, StoreError};

fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).unwrap();
}
fn earned_breach(a: &mut LocalAuthority) {
    act(a, Actor::Player, Command::BeginApprenticeship);
    act(
        a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(a, Actor::Player, Command::StartTrainingDuel);
    for _ in 0..12 {
        if a.state().phase != Phase::Dueling {
            break;
        }
        act(
            a,
            Actor::Player,
            Command::Draw {
                tool: Tool::SawWave,
                points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
            },
        );
        act(a, Actor::System, Command::Advance { ticks: 42 });
    }
    assert_eq!(a.state().phase, Phase::Won);
}
fn queue(a: &mut LocalAuthority) -> AiJob {
    let memory = Box::new(a.rival_memory_summary());
    act(
        a,
        Actor::System,
        Command::QueueRivalConversationV1 { memory },
    );
    a.state().pending_ai[0].clone()
}
fn context(job: &AiJob) -> &DialogueContext {
    job.observation.dialogue_context.as_ref().unwrap()
}
fn conversation(job: &AiJob) -> &ConversationEvidence {
    context(job)
        .evidence
        .as_ref()
        .unwrap()
        .conversation
        .as_deref()
        .unwrap()
}
fn result(job: &AiJob, output: ModelOutput) -> ModelResult {
    ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: Some("synthetic-contract".into()),
        model: "synthetic-no-inference".into(),
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        review_judgments: None,
        output,
    }
}
fn draft(job: &AiJob) -> ModelResult {
    result(
        job,
        ModelOutput::DialogueDraft {
            observation: context(job).facts[0].clone(),
            lesson: context(job).lessons[0].id,
            text: format!(
                "{} Prepare a closed circle for our next duel.",
                context(job).facts[0]
            ),
        },
    )
}
fn cancel(a: &mut LocalAuthority, job: &AiJob) {
    act(a, Actor::System, Command::ExpireAi { job_id: job.id });
}

#[test]
fn intent_and_anchor_follow_actual_breach_study_rematch_and_concession() {
    let mut a = LocalAuthority::memory();
    let initial = queue(&mut a);
    assert_eq!(conversation(&initial).intent, ConversationIntent::Teaching);
    assert!(!conversation(&initial).paused);
    assert!(
        context(&initial)
            .facts
            .iter()
            .any(|s| s == "Training is not paused.")
    );
    assert!(conversation(&initial).anchor.is_none());
    assert!(conversation(&initial).next_action.is_none());
    cancel(&mut a, &initial);
    earned_breach(&mut a);
    let reflection = queue(&mut a);
    assert_eq!(
        conversation(&reflection).intent,
        ConversationIntent::Reflection
    );
    assert!(matches!(
        conversation(&reflection).anchor.as_ref().unwrap().value,
        ConversationAnchor::Outcome(_)
    ));
    assert_eq!(context(&reflection).facts.len(), 1);
    assert!(
        context(&reflection).facts[0].contains("duel 1")
            && context(&reflection).facts[0].contains("arc 36")
    );
    assert_eq!(
        context(&reflection).lessons[0].id,
        LessonId::ReflectEncounter
    );
    let mut generic = draft(&reflection);
    if let ModelOutput::DialogueDraft { observation, .. } = &mut generic.output {
        *observation = "This duel is in preparation.".into();
    }
    assert!(!generic.valid_for(&reflection));
    cancel(&mut a, &reflection);
    act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
    act(&mut a, Actor::Player, Command::Rematch);
    let rematch = queue(&mut a);
    assert_eq!(conversation(&rematch).intent, ConversationIntent::Rematch);
    assert_eq!(
        conversation(&rematch).next_action.as_ref().unwrap().id,
        LessonId::DrawCircle
    );
    assert_eq!(context(&rematch).lessons[0].id, LessonId::PlanRematch);
    assert!(matches!(
        conversation(&rematch).anchor.as_ref().unwrap().value,
        ConversationAnchor::Learning(_)
    ));
    assert!(context(&rematch).facts[0].contains("studying duel 1"));
    cancel(&mut a, &rematch);
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(&mut a, Actor::Player, Command::StartTrainingDuel);
    act(&mut a, Actor::Player, Command::Concede);
    let conceded = queue(&mut a);
    assert!(context(&conceded).facts[0].contains("duel 2, you conceded"));
    assert!(!context(&conceded).facts[0].contains("learned"));
    assert_eq!(
        conversation(&conceded).intent,
        ConversationIntent::Reflection
    );
    assert_eq!(
        conceded
            .campaign_memory()
            .unwrap()
            .learning_event
            .as_ref()
            .unwrap()
            .value
            .source
            .encounter,
        1
    );
    a.verify_history().unwrap();
}

#[test]
fn pinned_source_survives_revision_archival_reopen_and_duplicate_receipts_without_rewards() {
    let directory = std::env::temp_dir().join(format!(
        "rithmatics-conversation-durable-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    earned_breach(&mut a);
    act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
    act(&mut a, Actor::Player, Command::Rematch);
    let root = queue(&mut a);
    let pinned = conversation(&root).clone();
    let inventory = a.state().player.chalk;
    let progress = a.state().apprenticeship.clone();
    let mut job = root;
    for round in 0..2 {
        assert_eq!(conversation(&job), &pinned);
        let output = draft(&job);
        act(
            &mut a,
            Actor::System,
            Command::CompleteAi { result: output },
        );
        assert!(a.state().dialogue_source.is_none());
        job = a.state().pending_ai[0].clone();
        assert_eq!(job.prompt_version, CONVERSATION_REVIEW_VERSION);
        assert_eq!(conversation(&job), &pinned);
        let text = job.proposal.as_ref().unwrap().text.clone();
        let request = Request {
            id: a.next_command_id(),
            expected_revision: a.state().revision,
            actor: Actor::System,
            command: Command::CompleteAi {
                result: result(
                    &job,
                    ModelOutput::DialogueAssessment {
                        verdict: if round == 0 {
                            ReviewVerdict::Unclear
                        } else {
                            ReviewVerdict::Supported
                        },
                        claim: text,
                        assessment: "Synthetic contract only; not semantic inference.".into(),
                    },
                ),
            },
        };
        let events = a.execute(request.clone()).unwrap();
        a.checkpoint().unwrap();
        let expected = a.state().clone();
        drop(a);
        a = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(a.state(), &expected);
        assert_eq!(a.execute(request).unwrap(), events);
        if round == 0 {
            job = a.state().pending_ai[0].clone();
        }
    }
    assert_eq!(a.state().player.chalk, inventory);
    assert_eq!(a.state().apprenticeship, progress);
    let source = a.state().dialogue_source.clone().unwrap();
    assert_eq!(source.catalog_version, CONVERSATION_CATALOG_VERSION);
    assert_eq!(
        source.evidence.as_ref().unwrap().conversation.as_deref(),
        Some(&pinned)
    );
    for _ in 0..128 {
        act(&mut a, Actor::System, Command::Advance { ticks: 1 });
    }
    a.checkpoint().unwrap();
    drop(a);
    a = LocalAuthority::open_existing(&path).unwrap();
    a.verify_history().unwrap();
    assert_eq!(a.state().dialogue_source, Some(source));
    drop(a);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn pause_or_study_invalidates_pending_context_and_forged_memory_cannot_queue() {
    for study in [false, true] {
        let mut a = LocalAuthority::memory();
        earned_breach(&mut a);
        let job = queue(&mut a);
        if study {
            act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
        } else {
            act(&mut a, Actor::System, Command::SetPaused { paused: true });
        }
        let before = a.state().clone();
        assert!(matches!(
            a.command(
                Actor::System,
                Command::CompleteAi {
                    result: draft(&job)
                }
            ),
            Err(StoreError::Command(CommandError::Stale))
        ));
        assert_eq!(a.state(), &before);
        assert!(a.state().dialogue_source.is_none());
    }
    let mut a = LocalAuthority::memory();
    let memory = Box::new(a.rival_memory_summary());
    assert!(matches!(
        a.command(Actor::Player, Command::QueueRivalConversationV1 { memory }),
        Err(StoreError::Command(CommandError::Unauthorized))
    ));
    assert!(
        a.command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: CONVERSATION_DIALOGUE_VERSION.into()
            }
        )
        .is_err()
    );
    let mut memory = a.rival_memory_summary();
    memory.last_breach = Some(game_core::memory::Sourced {
        event_sequence: 0,
        value: BreachLesson {
            encounter: 1,
            player_won: true,
            breached_arc: 36,
        },
    });
    assert!(
        a.command(
            Actor::System,
            Command::QueueRivalConversationV1 {
                memory: Box::new(memory)
            }
        )
        .is_err()
    );
    assert!(a.batches().is_empty());
}

#[test]
fn redrawn_weak_arc_invalidates_review_even_with_same_support_and_action() {
    use game_core::Vec2;
    fn dented(angle: f32) -> Vec<Vec2> {
        circle_fixture(PLAYER_CENTER, 0.32, 0.2)
            .into_iter()
            .map(|point| {
                let offset = point - PLAYER_CENTER;
                PLAYER_CENTER
                    + Vec2::new(
                        offset.x * angle.cos() - offset.y * angle.sin(),
                        offset.x * angle.sin() + offset.y * angle.cos(),
                    )
            })
            .collect()
    }
    let mut a = LocalAuthority::memory();
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(&mut a, Actor::Player, Command::StartTrainingDuel);
    act(&mut a, Actor::Player, Command::Concede);
    act(&mut a, Actor::Player, Command::Rematch);
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: dented(0.9),
        },
    );
    let generation = queue(&mut a);
    let old_arc = generation.observation.player_weak_arc.unwrap();
    let old_conversation = conversation(&generation).clone();
    let output = result(
        &generation,
        ModelOutput::DialogueDraft {
            observation: context(&generation).facts[0].clone(),
            lesson: LessonId::PlanRematch,
            text: format!(
                "You conceded duel 1. Inspect your current weak arc {old_arc} before beginning again."
            ),
        },
    );
    act(
        &mut a,
        Actor::System,
        Command::CompleteAi { result: output },
    );
    let review = a.state().pending_ai[0].clone();
    let focused = context(&review)
        .focused_review_sources(review.proposal.as_ref().unwrap(), &review.observation)
        .unwrap();
    assert!(
        focused
            .accepted_facts
            .iter()
            .any(|s| s.contains(&format!("weakest facing circle arc is {old_arc}")))
    );
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::Erase,
            points: vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.02],
        },
    );
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: dented(2.2),
        },
    );
    let new_arc = a.state().rival_observation().player_weak_arc.unwrap();
    assert_ne!(new_arc, old_arc);
    assert!(
        a.state()
            .player
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .all(|a| a.support == 0.0)
    );
    let current = a.state().dialogue_context_for(CAMPAIGN_DIALOGUE_VERSION);
    assert_eq!(current.lessons[0], old_conversation.next_action.unwrap());
    let text = review.proposal.as_ref().unwrap().text.clone();
    let before = a.state().clone();
    assert!(matches!(
        a.command(
            Actor::System,
            Command::CompleteAi {
                result: result(
                    &review,
                    ModelOutput::DialogueAssessment {
                        verdict: ReviewVerdict::Supported,
                        claim: text,
                        assessment: "Synthetic approval must not survive a changed board.".into(),
                    }
                )
            }
        ),
        Err(StoreError::Command(CommandError::Stale))
    ));
    assert_eq!(a.state(), &before);
    assert!(a.state().dialogue_source.is_none());
}
