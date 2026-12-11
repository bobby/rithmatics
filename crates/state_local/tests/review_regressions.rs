use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use state_local::{LocalAuthority, StoreError};
use std::{
    fs,
    process::{Command as Process, Stdio},
    time::{Duration, Instant},
};

#[test]
fn successful_empty_event_requests_still_reserve_their_command_id() {
    let mut authority = LocalAuthority::memory();
    let noop = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::System,
        command: Command::Advance { ticks: 1 },
    };
    assert!(authority.execute(noop.clone()).unwrap().is_empty());
    let collision = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::Player,
        command: Command::Refill,
    };
    assert!(matches!(
        authority.execute(collision),
        Err(StoreError::IdCollision)
    ));
    authority.command(Actor::Player, Command::Refill).unwrap();
    assert!(
        authority.execute(noop).unwrap().is_empty(),
        "retry returns original success despite state changes"
    );
}

#[test]
fn cross_job_result_filename_cannot_apply_a_different_pending_result() {
    let dir = std::env::temp_dir().join(format!("rithmatics-cross-job-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut authority = LocalAuthority::memory();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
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
                kind: JobKind::Dialogue,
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
    let dialogue = authority
        .state()
        .pending_ai
        .iter()
        .find(|j| j.kind == JobKind::Dialogue)
        .unwrap()
        .clone();
    let tactic = authority
        .state()
        .pending_ai
        .iter()
        .find(|j| j.kind == JobKind::Tactic)
        .unwrap()
        .clone();
    authority.sync_ai(&dir).unwrap();
    let wrong_file_result = ModelResult {
        provider_id: None,
        job_id: dialogue.id,
        context_revision: dialogue.observation.revision,
        prompt_version: dialogue.prompt_version,
        model: "fixture".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: ModelOutput::Dialogue {
            text: "This result belongs to the other job.".into(),
        },
    };
    let before = authority.state().dialogue.clone();
    fs::write(
        dir.join(format!("{}.result.json", tactic.id)),
        serde_json::to_vec(&wrong_file_result).unwrap(),
    )
    .unwrap();
    authority.sync_ai(&dir).unwrap();
    assert_eq!(authority.state().dialogue, before);
    assert!(
        authority
            .state()
            .pending_ai
            .iter()
            .any(|j| j.id == dialogue.id)
    );
    assert!(
        !authority
            .state()
            .pending_ai
            .iter()
            .any(|j| j.id == tactic.id)
    );
    assert!(dir.join(format!("{}.rejected.json", tactic.id)).exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn child_holds_journal_until_killed() {
    let Some(path) = std::env::var_os("RITHMATICS_CRASH_TEST_JOURNAL") else {
        return;
    };
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, Command::Refill).unwrap();
    fs::write(
        std::path::Path::new(&path).with_extension("ready"),
        b"ready",
    )
    .unwrap();
    std::thread::sleep(Duration::from_secs(30));
    drop(authority);
}

#[test]
fn a_killed_writer_releases_the_os_lock_and_preserves_committed_events() {
    let dir =
        std::env::temp_dir().join(format!("rithmatics-crash-recovery-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("history.json");
    let mut child = Process::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_holds_journal_until_killed"])
        .env("RITHMATICS_CRASH_TEST_JOURNAL", &path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !path.with_extension("ready").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let ready = path.with_extension("ready").exists();
    let locked = matches!(LocalAuthority::open(&path), Err(StoreError::Locked));
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(ready && locked, "child held the exclusive journal lock");
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(restored.batches().len(), 1);
    assert_eq!(restored.state().player.chalk, INITIAL_CHALK);
    drop(restored);
    fs::remove_dir_all(dir).unwrap();
}
