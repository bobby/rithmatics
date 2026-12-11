use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use state_local::{LocalAuthority, StoreError};
use std::path::{Path, PathBuf};
fn root(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("rithmatics-bridge-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn queued(a: &mut LocalAuthority) {
    a.command(
        Actor::System,
        Command::QueueAi {
            kind: JobKind::Dialogue,
        },
    )
    .unwrap();
}
fn envelope(a: &LocalAuthority) -> Value {
    let job = &a.state().pending_ai[0];
    let result = ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "recorded-bridge-not-live".into(),
        response_hash: "a".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        output: ModelOutput::Dialogue {
            text: "Let's practice.".into(),
        },
        review_judgments: None,
    };
    json!({"transport_version":1,"stream_id":a.stream_id(),"request_sha256":format!("{:x}", Sha256::digest(serde_json::to_vec(job).unwrap())),"outcome":{"Result":result}})
}
fn delivery(a: &LocalAuthority, spool: &Path) -> PathBuf {
    spool.join(format!(
        "{}.{}.bridge.json",
        a.stream_id(),
        a.state().pending_ai[0].id
    ))
}
#[test]
fn scoped_delivery_is_single_effect_and_survives_checkpoint_full_audit_and_reopen() {
    let root = root("accepted");
    let path = root.join("history.json");
    let spool = root.join("spool");
    let mut a = LocalAuthority::open(&path).unwrap();
    queued(&mut a);
    let before = a.state().clone();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &before); // Metadata publication is not a domain command.
    let metadata: Value =
        serde_json::from_slice(&std::fs::read(spool.join("transport.json")).unwrap()).unwrap();
    assert_eq!(metadata["stream_id"], a.stream_id());
    let payload = envelope(&a);
    let destination = delivery(&a, &spool);
    std::fs::write(&destination, serde_json::to_vec(&payload).unwrap()).unwrap();
    a.sync_ai(&spool).unwrap();
    assert!(a.state().pending_ai.is_empty());
    assert_eq!(a.state().dialogue, "Let's practice.");
    let accepted = a.state().clone();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &accepted);
    a.checkpoint().unwrap();
    a.verify_history().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &accepted);
    assert!(destination.exists());
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn wrong_stream_hash_job_or_oversized_delivery_cannot_retire_fresh_work() {
    let root = root("invalid");
    let spool = root.join("spool");
    let mut a = LocalAuthority::memory();
    queued(&mut a);
    a.sync_ai(&spool).unwrap();
    let expected = a.state().clone();
    for field in [
        "stream_id",
        "request_sha256",
        "job_id",
        "malformed_other_job",
        "oversized",
    ] {
        let mut payload = envelope(&a);
        match field {
            "stream_id" => payload[field] = json!("0".repeat(64)),
            "request_sha256" => payload[field] = json!("0".repeat(64)),
            "job_id" => payload["outcome"]["Result"][field] = json!(999),
            "malformed_other_job" => payload["outcome"] = json!({"Result":{"job_id":999}}),
            _ => {}
        }
        let bytes = if field == "oversized" {
            vec![b' '; 66_049]
        } else {
            serde_json::to_vec(&payload).unwrap()
        };
        std::fs::write(delivery(&a, &spool), bytes).unwrap();
        a.sync_ai(&spool).unwrap();
        assert_eq!(a.state(), &expected);
    }
    let previous = std::fs::read(spool.join("transport.json")).unwrap();
    let mut other = LocalAuthority::memory();
    queued(&mut other);
    assert_ne!(a.stream_id(), other.stream_id());
    assert!(matches!(
        other.sync_ai(&spool),
        Err(StoreError::Incompatible)
    ));
    assert_eq!(
        std::fs::read(spool.join("transport.json")).unwrap(),
        previous
    );
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn scoped_scheduled_result_waits_for_due_and_resume_then_costs_chalk_once() {
    let root = root("scheduled");
    let spool = root.join("spool");
    let mut a = LocalAuthority::memory();
    for (actor, command) in [
        (
            Actor::Player,
            Command::Draw {
                tool: Tool::CircleSimpleV1,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        ),
        (Actor::Player, Command::StartTrainingDuel),
        (
            Actor::System,
            Command::QueueTactic {
                due_tick: 180,
                prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
            },
        ),
        (Actor::System, Command::SetPaused { paused: true }),
    ] {
        a.command(actor, command).unwrap();
    }
    a.sync_ai(&spool).unwrap();
    let mut payload = envelope(&a);
    payload["outcome"]["Result"]["output"] = json!({"Tactic":{"tactic":"PressureBrace"}});
    std::fs::write(delivery(&a, &spool), serde_json::to_vec(&payload).unwrap()).unwrap();
    let held = a.state().clone();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &held);
    a.command(Actor::System, Command::SetPaused { paused: false })
        .unwrap();
    a.command(Actor::System, Command::Advance { ticks: 120 })
        .unwrap();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state().rival.chalk, INITIAL_CHALK);
    a.command(Actor::System, Command::Advance { ticks: 60 })
        .unwrap();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state().rival.chalk, INITIAL_CHALK - 600);
    assert_eq!(a.state().projectiles[0].tool, Tool::SawWave);
    let accepted = a.state().clone();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &accepted);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn scoped_unavailable_expires_only_its_bound_job_without_provider_text() {
    let root = root("unavailable");
    let spool = root.join("spool");
    let mut a = LocalAuthority::memory();
    queued(&mut a);
    a.sync_ai(&spool).unwrap();
    let mut payload = envelope(&a);
    payload["outcome"] = json!("Unavailable");
    std::fs::write(delivery(&a, &spool), serde_json::to_vec(&payload).unwrap()).unwrap();
    a.sync_ai(&spool).unwrap();
    assert!(a.state().pending_ai.is_empty());
    let expired = a.state().clone();
    a.sync_ai(&spool).unwrap();
    assert_eq!(a.state(), &expired);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn bound_invalid_dialogue_retires_and_allows_a_new_request() {
    for failure in ["empty", "bad_output", "malformed"] {
        let root = root(&format!("invalid-bound-{failure}"));
        let spool = root.join("spool");
        let mut a = LocalAuthority::memory();
        queued(&mut a);
        a.sync_ai(&spool).unwrap();
        let id = a.state().pending_ai[0].id;
        let mut payload = envelope(&a);
        match failure {
            "empty" => payload["outcome"]["Result"]["output"] = json!({"Dialogue":{"text":""}}),
            "bad_output" => payload["outcome"]["Result"]["output"] = json!({"Unknown":{}}),
            _ => payload["outcome"] = json!("malformed"),
        }
        std::fs::write(delivery(&a, &spool), serde_json::to_vec(&payload).unwrap()).unwrap();
        a.sync_ai(&spool).unwrap();
        assert!(a.state().pending_ai.is_empty());
        queued(&mut a);
        assert_eq!(a.state().pending_ai.len(), 1);
        assert_ne!(a.state().pending_ai[0].id, id);
        a.verify_history().unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}
