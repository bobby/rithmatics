use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use state_local::*;

#[test]
fn cancelled_or_failed_jobs_are_retired_without_calling_a_provider() {
    let dir = std::env::temp_dir().join(format!("rithmatics-cancel-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut authority = LocalAuthority::memory();
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Dialogue,
            },
        )
        .unwrap();
    let id = authority.state().pending_ai[0].id;
    authority.sync_ai(&dir).unwrap();
    authority
        .command(Actor::System, Command::ExpireAi { job_id: id })
        .unwrap();
    authority.sync_ai(&dir).unwrap();
    assert!(!dir.join(format!("{id}.request.json")).exists());
    assert!(dir.join(format!("{id}.cancelled.json")).exists());
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Dialogue,
            },
        )
        .unwrap();
    let id = authority.state().pending_ai[0].id;
    std::fs::write(dir.join(format!("{id}.failure.json")), b"{}").unwrap();
    authority.sync_ai(&dir).unwrap();
    assert!(authority.state().pending_ai.is_empty());
    assert!(authority.state().dialogue.contains("unavailable"));
    std::fs::remove_dir_all(dir).unwrap();
}

fn result(job: &AiJob, output: ModelOutput) -> ModelResult {
    ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "recorded-fixture-v1".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 20,
        output_tokens: 10,
        output,
    }
}

#[test]
fn durable_outbox_and_accepted_dialogue_survive_restart_without_provider_calls() {
    let dir = std::env::temp_dir().join(format!("rithmatics-ai-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("history.json");
    let spool = dir.join("spool");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Dialogue,
            },
        )
        .unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority.sync_ai(&spool).unwrap();
    assert!(spool.join(format!("{}.request.json", job.id)).exists());
    drop(authority);
    let mut restored = LocalAuthority::open(&path).unwrap();
    let output = result(
        &job,
        ModelOutput::Dialogue {
            text: "We have not fought yet. Show me your circle.".into(),
        },
    );
    std::fs::write(
        spool.join(format!("{}.result.json", job.id)),
        serde_json::to_vec(&output).unwrap(),
    )
    .unwrap();
    restored.sync_ai(&spool).unwrap();
    assert!(restored.state().pending_ai.is_empty());
    let revision = restored.state().revision;
    restored.sync_ai(&spool).unwrap();
    assert_eq!(restored.state().revision, revision);
    drop(restored);
    let replayed = LocalAuthority::open(&path).unwrap();
    assert!(replayed.state().dialogue.contains("not fought yet"));
    drop(replayed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stale_tactics_and_incompatible_results_cannot_spend_chalk_or_act() {
    let mut authority = LocalAuthority::memory();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.1),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    for _ in 0..2 {
        authority
            .command(Actor::System, Command::Advance { ticks: 120 })
            .unwrap();
    }
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Tactic,
            },
        )
        .unwrap();
    let job = authority.state().pending_ai[0].clone();
    let wrong_kind = result(
        &job,
        ModelOutput::Dialogue {
            text: "Wrong type".into(),
        },
    );
    assert!(
        authority
            .command(Actor::System, Command::CompleteAi { result: wrong_kind })
            .is_err()
    );
    for _ in 0..2 {
        authority
            .command(Actor::System, Command::Advance { ticks: 120 })
            .unwrap();
    }
    let before = authority.state().clone();
    let stale = result(
        &job,
        ModelOutput::Tactic {
            tactic: Tactic::SendChalkling,
        },
    );
    assert!(
        authority
            .command(Actor::System, Command::CompleteAi { result: stale })
            .is_err()
    );
    assert_eq!(*authority.state(), before);
    authority
        .command(Actor::System, Command::ExpireAi { job_id: job.id })
        .unwrap();
    assert!(authority.state().pending_ai.is_empty());
}

#[test]
fn valid_model_tactic_is_applied_once_and_pending_requests_are_bounded() {
    let mut authority = LocalAuthority::memory();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.1),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    for _ in 0..2 {
        authority
            .command(Actor::System, Command::Advance { ticks: 120 })
            .unwrap();
    }
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Tactic,
            },
        )
        .unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Tactic,
            },
        )
        .unwrap();
    assert_eq!(authority.state().pending_ai.len(), 1);
    let job = authority.state().pending_ai[0].clone();
    let output = result(
        &job,
        ModelOutput::Tactic {
            tactic: Tactic::SendChalkling,
        },
    );
    authority
        .command(
            Actor::System,
            Command::CompleteAi {
                result: output.clone(),
            },
        )
        .unwrap();
    assert_eq!(authority.state().chalklings[0].owner, Actor::Rival);
    assert!(authority.state().projectiles.is_empty());
    let chalk = authority.state().rival.chalk;
    assert!(
        authority
            .command(Actor::System, Command::CompleteAi { result: output })
            .is_err()
    );
    assert_eq!(authority.state().rival.chalk, chalk);
}

#[test]
fn versioned_prompts_preserve_legacy_queue_replay_and_pin_new_requests() {
    use game_core::ai::{CURRENT_PROMPT_VERSION, PROMPT_VERSION};
    let path = std::env::temp_dir().join(format!(
        "rithmatics-prompt-versions-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Dialogue,
            },
        )
        .unwrap();
    let legacy = authority.state().pending_ai[0].clone();
    assert_eq!(legacy.prompt_version, PROMPT_VERSION);
    authority
        .command(Actor::System, Command::ExpireAi { job_id: legacy.id })
        .unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: CURRENT_PROMPT_VERSION.into(),
            },
        )
        .unwrap();
    assert_eq!(
        authority.state().pending_ai[0].prompt_version,
        CURRENT_PROMPT_VERSION
    );
    let state = authority.state().clone();
    assert!(
        authority
            .command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: "unreviewed-version".into()
                }
            )
            .is_err()
    );
    assert_eq!(*authority.state(), state);
    drop(authority);
    let reopened = LocalAuthority::open(&path).unwrap();
    assert_eq!(*reopened.state(), state);
    drop(reopened);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(path.with_extension("lock")).unwrap();
}
