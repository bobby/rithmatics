use game_core::{Vec2, ai::*, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;
use std::{fs, path::PathBuf};

fn prepared() -> LocalAuthority {
    let mut authority = LocalAuthority::memory();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority
}
fn advance(authority: &mut LocalAuthority, mut ticks: u32) {
    while ticks > 0 {
        let step = ticks.min(120);
        authority
            .command(Actor::System, Command::Advance { ticks: step })
            .unwrap();
        ticks -= step;
    }
}
fn directory(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("rithmatics-schedule-{}-{name}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}
fn result(job: &AiJob) -> ModelResult {
    ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "fixture-no-inference".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: ModelOutput::Tactic {
            tactic: Tactic::ProbeWeakArc,
        },
    }
}
fn write_result(spool: &std::path::Path, job: &AiJob) {
    fs::write(
        spool.join(format!("{}.result.json", job.id)),
        serde_json::to_vec(&result(job)).unwrap(),
    )
    .unwrap();
}

#[test]
fn ready_prefetch_waits_for_due_time_and_pause_then_spends_once() {
    let mut authority = prepared();
    let spool = directory("ready");
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    assert_eq!(job.scheduled_tick, Some(180));
    assert_eq!(job.observation.tick, 0);
    authority.sync_ai(&spool).unwrap();
    write_result(&spool, &job);
    authority.sync_ai(&spool).unwrap();
    assert_eq!(authority.state().rival.chalk, INITIAL_CHALK);
    assert!(authority.state().projectiles.is_empty());
    advance(&mut authority, 180);
    authority
        .command(Actor::System, Command::SetPaused { paused: true })
        .unwrap();
    authority.sync_ai(&spool).unwrap();
    assert_eq!(authority.state().pending_ai.len(), 1);
    authority
        .command(Actor::System, Command::SetPaused { paused: false })
        .unwrap();
    authority.sync_ai(&spool).unwrap();
    let accepted = authority.state().clone();
    assert_eq!(accepted.rival.chalk, INITIAL_CHALK - 600);
    assert_eq!(accepted.projectiles.len(), 1);
    assert_eq!(accepted.next_rival_tick, 420);
    authority.sync_ai(&spool).unwrap();
    assert_eq!(*authority.state(), accepted);
    fs::remove_dir_all(spool).unwrap();
}

#[test]
fn unavailable_provider_has_one_request_one_fallback_then_can_try_a_new_turn() {
    let mut authority = prepared();
    authority.drive_rival(true).unwrap();
    advance(&mut authority, 299);
    assert!(authority.drive_rival(true).unwrap().is_empty());
    assert_eq!(authority.state().ai_jobs_requested, 1);
    advance(&mut authority, 1);
    authority.drive_rival(true).unwrap();
    assert!(authority.state().pending_ai.is_empty());
    assert_eq!(authority.state().rival.chalk, INITIAL_CHALK - 600);
    assert_eq!(authority.state().ai_jobs_requested, 1);
    assert!(authority.drive_rival(true).unwrap().is_empty());
    advance(&mut authority, 60);
    authority.drive_rival(true).unwrap();
    assert_eq!(authority.state().ai_jobs_requested, 2);
    assert_eq!(authority.state().pending_ai[0].scheduled_tick, Some(540));
}

#[test]
fn explicit_failure_does_not_requeue_the_same_turn() {
    let mut authority = prepared();
    let spool = directory("failed");
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority.sync_ai(&spool).unwrap();
    fs::write(spool.join(format!("{}.failure.json", job.id)), b"{}").unwrap();
    authority.sync_ai(&spool).unwrap();
    for _ in 0..3 {
        assert!(authority.drive_rival(true).unwrap().is_empty());
    }
    assert_eq!(authority.state().ai_failed_turn, Some(180));
    advance(&mut authority, 180);
    authority.drive_rival(true).unwrap();
    assert_eq!(authority.state().ai_jobs_requested, 1);
    assert_eq!(authority.state().rival.chalk, INITIAL_CHALK - 600);
    fs::remove_dir_all(spool).unwrap();
}

#[test]
fn changed_turn_or_construction_rejects_the_old_proposal() {
    for changed_turn in [false, true] {
        let mut authority = prepared();
        let spool = directory(if changed_turn {
            "changed-turn"
        } else {
            "changed-brace"
        });
        authority.drive_rival(true).unwrap();
        let job = authority.state().pending_ai[0].clone();
        authority.sync_ai(&spool).unwrap();
        if !changed_turn {
            authority
                .command(
                    Actor::Player,
                    Command::Draw {
                        tool: Tool::Brace,
                        points: vec![
                            PLAYER_CENTER - Vec2::Y * 0.32,
                            PLAYER_CENTER + Vec2::Y * 0.32,
                        ],
                    },
                )
                .unwrap();
        }
        advance(&mut authority, 180);
        if changed_turn {
            authority
                .command(
                    Actor::Rival,
                    Command::RivalPlan {
                        tactic: Tactic::ProbeWeakArc,
                    },
                )
                .unwrap();
        }
        write_result(&spool, &job);
        authority.sync_ai(&spool).unwrap();
        assert!(authority.state().pending_ai.is_empty());
        assert!(spool.join(format!("{}.rejected.json", job.id)).exists());
        authority.drive_rival(true).unwrap();
        assert_eq!(authority.state().rival.chalk, INITIAL_CHALK - 600);
        assert_eq!(authority.state().ai_jobs_requested, 1);
        fs::remove_dir_all(spool).unwrap();
    }
}

#[test]
fn legacy_unscheduled_tactics_keep_their_original_due_and_age_checks() {
    let mut authority = prepared();
    assert!(
        authority
            .command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Tactic,
                    prompt_version: CURRENT_PROMPT_VERSION.into(),
                }
            )
            .is_err()
    );
    advance(&mut authority, 180);
    authority
        .command(
            Actor::System,
            Command::QueueAi {
                kind: JobKind::Tactic,
            },
        )
        .unwrap();
    let job = authority.state().pending_ai[0].clone();
    assert_eq!(job.scheduled_tick, None);
    assert!(
        !serde_json::to_string(&job)
            .unwrap()
            .contains("scheduled_tick")
    );
    advance(&mut authority, 181);
    assert!(
        authority
            .command(
                Actor::System,
                Command::CompleteAi {
                    result: result(&job)
                }
            )
            .is_err()
    );
}

#[test]
fn a_result_polled_at_the_grace_boundary_wins_before_fallback() {
    let mut authority = prepared();
    let spool = directory("boundary");
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority.sync_ai(&spool).unwrap();
    advance(&mut authority, 300);
    write_result(&spool, &job);
    authority.sync_ai(&spool).unwrap();
    authority.drive_rival(true).unwrap();
    assert_eq!(authority.state().rival.chalk, INITIAL_CHALK - 600);
    assert!(
        authority
            .batches()
            .iter()
            .all(|batch| !matches!(batch.request.command, Command::RivalPlan { .. }))
    );
    fs::remove_dir_all(spool).unwrap();
}

#[test]
fn ready_scheduled_job_survives_restart_and_does_not_run_when_models_are_disabled() {
    let directory = directory("restart");
    let path = directory.join("history.json");
    let spool = directory.join("spool");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority.sync_ai(&spool).unwrap();
    write_result(&spool, &job);
    let state = authority.state().clone();
    drop(authority);
    let mut authority = LocalAuthority::open(&path).unwrap();
    assert_eq!(*authority.state(), state);
    authority.drive_rival(false).unwrap();
    authority.sync_ai(&spool).unwrap();
    assert!(authority.state().pending_ai.is_empty());
    assert!(spool.join(format!("{}.cancelled.json", job.id)).exists());
    assert_eq!(authority.state().rival.chalk, INITIAL_CHALK);
    drop(authority);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn direct_completion_cannot_bypass_due_time_or_turn_deadline() {
    for late_request in [false, true] {
        let mut authority = prepared();
        if late_request {
            advance(&mut authority, 180);
        }
        authority.drive_rival(true).unwrap();
        let job = authority.state().pending_ai[0].clone();
        if late_request {
            advance(&mut authority, 121);
        }
        let before = authority.state().clone();
        assert!(
            authority
                .command(
                    Actor::System,
                    Command::CompleteAi {
                        result: result(&job)
                    }
                )
                .is_err()
        );
        assert_eq!(*authority.state(), before);
    }
}

#[test]
fn pre_scheduling_v3_model_history_replays_without_rewriting() {
    // Real model history recorded by clean a9526b0 before scheduled jobs existed.
    let directory = directory("legacy-v3");
    let path = directory.join("history.json");
    let bytes = include_bytes!("../../../fixtures/ai/pre-scheduling-v3-history.json");
    fs::write(&path, bytes).unwrap();
    let authority = LocalAuthority::open(&path).unwrap();
    assert_eq!(authority.state().encounter, 2);
    assert_eq!(authority.state().memory.encounters, 1);
    assert!(authority.state().pending_ai.is_empty());
    assert_eq!(
        authority
            .batches()
            .iter()
            .flat_map(|b| &b.events)
            .filter(|e| matches!(e, Event::AiCompleted { .. }))
            .count(),
        4
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    drop(authority);
    fs::remove_dir_all(directory).unwrap();
}
