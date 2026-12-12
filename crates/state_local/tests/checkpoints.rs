use game_core::{Vec2, ai::*, geometry::circle_fixture, simulation::*};
use serde_json::Value;
use sha2::{Digest, Sha256};
use state_local::{LocalAuthority, StoreError};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

struct Directory(PathBuf);
impl Directory {
    fn new(name: &str) -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "rithmatics-checkpoint-{name}-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> PathBuf {
        self.0.join("history.json")
    }
    fn archives(&self) -> PathBuf {
        self.0.join("history.json.history")
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn draw() -> Command {
    Command::Draw {
        tool: Tool::Circle,
        points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    }
}
fn rewrite_payload(path: &Path, mutate: impl FnOnce(&mut Value)) {
    let envelope: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut payload = envelope["payload"].clone();
    mutate(&mut payload);
    let raw = serde_json::value::to_raw_value(&payload).unwrap();
    #[derive(serde::Serialize)]
    struct Envelope {
        schema_version: u32,
        checksum: String,
        payload: Box<serde_json::value::RawValue>,
    }
    let output = Envelope {
        schema_version: 3,
        checksum: format!("{:x}", Sha256::digest(raw.get().as_bytes())),
        payload: raw,
    };
    fs::write(path, serde_json::to_vec(&output).unwrap()).unwrap();
}

#[test]
fn restart_restores_checkpoint_then_only_tail_preserving_all_receipts() {
    let directory = Directory::new("tail");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    let first = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::Player,
        command: draw(),
    };
    let outcome = authority.execute(first.clone()).unwrap();
    let cursor = authority.checkpoint().unwrap().unwrap();
    assert_eq!(cursor.batch_count, 1);
    assert_eq!(cursor.event_sequence, authority.state().revision);
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority.drive_rival(true).unwrap();
    let before = authority.state().clone();
    let stream = authority.stream_id().to_string();
    let envelopes = serde_json::to_value(authority.event_envelopes().collect::<Vec<_>>()).unwrap();
    drop(authority);
    let mut restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(restored.recovery_info().restored_checkpoint, Some(cursor));
    assert_eq!(restored.recovery_info().replayed_batches, 2);
    assert_eq!(*restored.state(), before);
    assert_eq!(restored.stream_id(), stream);
    assert_eq!(restored.execute(first).unwrap(), outcome);
    assert_eq!(*restored.state(), before);
    assert_eq!(
        serde_json::to_value(restored.event_envelopes().collect::<Vec<_>>()).unwrap(),
        envelopes
    );
    restored.verify_history().unwrap();
}

#[test]
fn no_op_ids_survive_an_automatic_checkpoint_with_zero_event_revision() {
    let directory = Directory::new("noops");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    let noop = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::System,
        command: Command::Advance { ticks: 1 },
    };
    authority.execute(noop.clone()).unwrap();
    for _ in 1..128 {
        authority
            .command(Actor::System, Command::Advance { ticks: 1 })
            .unwrap();
    }
    let cursor = authority.checkpoint_cursor().unwrap();
    assert_eq!(cursor.batch_count, 128);
    assert_eq!(cursor.event_sequence, 0);
    authority.command(Actor::Player, draw()).unwrap();
    let state = authority.state().clone();
    drop(authority);
    let mut restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(restored.recovery_info().replayed_batches, 1);
    assert_eq!(restored.next_command_id(), 130);
    assert!(restored.execute(noop).unwrap().is_empty());
    let collision = Request {
        id: 1,
        expected_revision: 0,
        actor: Actor::Player,
        command: Command::Refill,
    };
    assert!(matches!(
        restored.execute(collision),
        Err(StoreError::IdCollision)
    ));
    assert_eq!(*restored.state(), state);
    restored.verify_history().unwrap();
}

#[test]
fn pending_stroke_and_model_job_can_resume_from_snapshot_without_respending() {
    let directory = Directory::new("pending");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, draw()).unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority
        .command(
            Actor::Player,
            Command::StrokeChunk {
                stroke_id: 100,
                tool: Tool::Repair,
                index: 0,
                points: vec![
                    PLAYER_CENTER + Vec2::X * 0.32,
                    PLAYER_CENTER + Vec2::new(0.32, 0.01),
                ],
                finish: false,
            },
        )
        .unwrap();
    let chalk = authority.state().player.chalk;
    authority.checkpoint().unwrap();
    drop(authority);
    let mut restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(restored.recovery_info().replayed_batches, 0);
    assert_eq!(restored.state().pending_ai[0], job);
    assert_eq!(
        restored.state().pending_stroke.as_ref().unwrap().next_chunk,
        1
    );
    restored
        .command(
            Actor::Player,
            Command::StrokeChunk {
                stroke_id: 100,
                tool: Tool::Repair,
                index: 1,
                points: vec![],
                finish: true,
            },
        )
        .unwrap();
    assert_eq!(restored.state().player.chalk, chalk);
    for ticks in [120, 60] {
        restored
            .command(Actor::System, Command::Advance { ticks })
            .unwrap();
    }
    let result = ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version,
        model: "fixture".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: ModelOutput::Tactic {
            tactic: Tactic::ProbeWeakArc,
        },
    };
    restored
        .command(Actor::System, Command::CompleteAi { result })
        .unwrap();
    restored.verify_history().unwrap();
}

#[test]
fn legacy_upgrade_preserves_original_bytes_and_stores_only_new_tail() {
    let directory = Directory::new("upgrade");
    let path = directory.path();
    let original = include_bytes!("../../../fixtures/ai/pre-scheduling-v3-history.json");
    fs::write(&path, original).unwrap();
    let mut authority = LocalAuthority::open(&path).unwrap();
    assert_eq!(authority.recovery_info().source_format, 2);
    assert!(authority.checkpoint_cursor().is_none());
    assert_eq!(fs::read(&path).unwrap(), original);
    authority
        .command(Actor::System, Command::SetPaused { paused: true })
        .unwrap();
    let state = authority.state().clone();
    let archives: Vec<_> = fs::read_dir(directory.archives())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(archives.len(), 1);
    assert_eq!(fs::read(&archives[0]).unwrap(), original);
    let envelope: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(envelope["schema_version"], 3);
    assert_eq!(envelope["payload"]["batches"].as_array().unwrap().len(), 1);
    drop(authority);
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(*restored.state(), state);
    assert_eq!(restored.recovery_info().replayed_batches, 1);
    restored.verify_history().unwrap();
}

#[test]
fn failed_manifest_write_keeps_previous_save_and_orphan_archive_is_safe_to_retry() {
    let directory = Directory::new("failure");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, draw()).unwrap();
    let bytes = fs::read(&path).unwrap();
    let state = authority.state().clone();
    fs::create_dir(path.with_extension("pending")).unwrap();
    assert!(authority.checkpoint().is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(*authority.state(), state);
    assert!(authority.checkpoint_cursor().is_none());
    assert_eq!(fs::read_dir(directory.archives()).unwrap().count(), 1);
    fs::remove_dir(path.with_extension("pending")).unwrap();
    authority.checkpoint().unwrap();
    assert_eq!(fs::read_dir(directory.archives()).unwrap().count(), 1);
    drop(authority);
    let restored = LocalAuthority::open(&path).unwrap();
    assert_eq!(*restored.state(), state);
    restored.verify_history().unwrap();
}

#[test]
fn corruption_missing_archive_and_incompatible_snapshot_do_not_overwrite_history() {
    for variant in ["checksum", "archive", "cursor", "platform"] {
        let directory = Directory::new(variant);
        let path = directory.path();
        let mut authority = LocalAuthority::open(&path).unwrap();
        authority.command(Actor::Player, draw()).unwrap();
        authority.checkpoint().unwrap();
        drop(authority);
        match variant {
            "checksum" => {
                let mut bytes = fs::read(&path).unwrap();
                let index = bytes
                    .windows(64)
                    .position(|s| s.iter().all(|b| b.is_ascii_hexdigit()))
                    .unwrap();
                bytes[index] = if bytes[index] == b'a' { b'b' } else { b'a' };
                fs::write(&path, bytes).unwrap();
            }
            "archive" => {
                fs::remove_file(
                    fs::read_dir(directory.archives())
                        .unwrap()
                        .next()
                        .unwrap()
                        .unwrap()
                        .path(),
                )
                .unwrap();
            }
            "cursor" => {
                rewrite_payload(&path, |p| p["snapshot"]["cursor"]["batch_count"] = 0.into())
            }
            "platform" => rewrite_payload(&path, |p| {
                p["snapshot"]["platform"] = "foreign-platform".into()
            }),
            _ => unreachable!(),
        }
        let before = fs::read(&path).unwrap();
        assert!(LocalAuthority::open(&path).is_err(), "{variant}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn explicit_full_audit_detects_a_self_consistently_rechecksummed_false_projection() {
    let directory = Directory::new("audit");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, draw()).unwrap();
    authority.checkpoint().unwrap();
    drop(authority);
    rewrite_payload(&path, |p| {
        p["snapshot"]["state"]["player"]["chalk"] = 999.into()
    });
    // Checksums are corruption detection, not authentication of manually replaced local data.
    let restored = LocalAuthority::open(&path).unwrap();
    assert!(matches!(
        restored.verify_history(),
        Err(StoreError::Corrupt)
    ));
}

#[test]
fn event_envelopes_keep_tick_encounter_sequence_and_causation_across_checkpoints() {
    let directory = Directory::new("envelopes");
    let path = directory.path();
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority.command(Actor::Player, draw()).unwrap();
    authority
        .command(Actor::Player, Command::StartDuel)
        .unwrap();
    authority
        .command(Actor::System, Command::Advance { ticks: 60 })
        .unwrap();
    authority.command(Actor::Player, Command::Concede).unwrap();
    authority.checkpoint().unwrap();
    let rematch_id = authority.next_command_id();
    authority.command(Actor::Player, Command::Rematch).unwrap();
    let mut count = 0;
    for envelope in authority.event_envelopes() {
        count += 1;
        assert_eq!(envelope.sequence, count);
        assert_eq!(envelope.schema_version, 2);
        assert_eq!(envelope.stream_id, authority.stream_id());
        if matches!(envelope.event, Event::TickAdvanced { tick: 60 }) {
            assert_eq!(envelope.logical_tick, 60);
            assert_eq!(envelope.causation_actor, Actor::System);
        }
        if matches!(envelope.event, Event::Rematched) {
            assert_eq!(envelope.causation_id, rematch_id);
            assert_eq!(envelope.encounter, 2);
            assert_eq!(envelope.logical_tick, 0);
        }
    }
    assert_eq!(count, authority.state().revision);
    authority.verify_history().unwrap();
}

#[test]
fn child_commits_checkpoint_and_tail_before_being_killed() {
    let Some(directory) = std::env::var_os("RITHMATICS_CHECKPOINT_CHILD") else {
        return;
    };
    let directory = PathBuf::from(directory);
    let mut authority = LocalAuthority::open(directory.join("history.json")).unwrap();
    for _ in 0..128 {
        authority
            .command(Actor::System, Command::Advance { ticks: 1 })
            .unwrap();
    }
    authority.command(Actor::Player, draw()).unwrap();
    fs::write(directory.join("ready"), b"committed").unwrap();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
fn killed_writer_recovers_checkpoint_tail_and_deduplication() {
    use std::{
        process::{Command as ProcessCommand, Stdio},
        time::{Duration, Instant},
    };
    let directory = Directory::new("killed");
    let mut child = ProcessCommand::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_commits_checkpoint_and_tail_before_being_killed",
        ])
        .env("RITHMATICS_CHECKPOINT_CHILD", &directory.0)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // This helper performs 128 durable commits while other tests also fsync. The
    // wait bounds liveness, not storage performance on a shared CI runner.
    let started = Instant::now();
    let deadline = started + Duration::from_secs(60);
    while !directory.0.join("ready").exists() && Instant::now() < deadline {
        assert!(
            child.try_wait().unwrap().is_none(),
            "checkpoint helper exited early"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let ready = directory.0.join("ready").exists();
    let locked = matches!(
        LocalAuthority::open(directory.path()),
        Err(StoreError::Locked)
    );
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        ready && locked,
        "checkpoint helper readiness after {:?}: ready={ready}, locked={locked}",
        started.elapsed()
    );
    let mut restored = LocalAuthority::open(directory.path()).unwrap();
    assert_eq!(
        restored
            .recovery_info()
            .restored_checkpoint
            .unwrap()
            .batch_count,
        128
    );
    assert_eq!(restored.recovery_info().replayed_batches, 1);
    assert!(restored.state().player.defense.is_some());
    let before = restored.state().clone();
    assert!(
        restored
            .execute(Request {
                id: 1,
                expected_revision: 0,
                actor: Actor::System,
                command: Command::Advance { ticks: 1 }
            })
            .unwrap()
            .is_empty()
    );
    assert_eq!(*restored.state(), before);
    restored.verify_history().unwrap();
}

#[test]
fn legacy_read_only_reopens_and_upgrade_keep_the_same_stream_identity() {
    let directory = Directory::new("legacy-identity");
    let path = directory.path();
    let original = include_bytes!("../../../fixtures/legacy-v2-journal.json");
    fs::write(&path, original).unwrap();
    let first = LocalAuthority::open_existing(&path).unwrap();
    let id = first.stream_id().to_string();
    let events = serde_json::to_value(first.event_envelopes().collect::<Vec<_>>()).unwrap();
    drop(first);
    let mut second = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(second.stream_id(), id);
    assert_eq!(
        serde_json::to_value(second.event_envelopes().collect::<Vec<_>>()).unwrap(),
        events
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    second.checkpoint().unwrap();
    drop(second);
    let upgraded = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(upgraded.stream_id(), id);
    assert_eq!(
        serde_json::to_value(upgraded.event_envelopes().collect::<Vec<_>>()).unwrap(),
        events
    );
    upgraded.verify_history().unwrap();
}

#[test]
fn existing_only_open_rejects_missing_paths_and_directories_without_creating_a_save() {
    let directory = Directory::new("existing-only");
    let missing_parent = directory.0.join("missing");
    let path = missing_parent.join("history.json");
    assert!(LocalAuthority::open_existing(&path).is_err());
    assert!(!missing_parent.exists());
    assert!(LocalAuthority::open_existing(&directory.0).is_err());
    assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 0);
    let fresh = LocalAuthority::open(&path).unwrap();
    assert_eq!(*fresh.state(), State::default());
}

#[test]
fn reserved_lock_and_temporary_suffixes_cannot_alias_the_history_file() {
    let directory = Directory::new("reserved");
    let bytes = include_bytes!("../../../fixtures/legacy-v2-journal.json");
    for suffix in ["lock", "LOCK", "pending", "PENDING"] {
        let path = directory.0.join(format!("history.{suffix}"));
        fs::write(&path, bytes).unwrap();
        assert!(LocalAuthority::open_existing(&path).is_err());
        assert!(LocalAuthority::open(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}
