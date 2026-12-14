//! Scoped device bridge envelopes; transport never replaces authoritative validation.
use crate::{LocalAuthority, StoreError};
use game_core::{
    RULESET, SCHEMA_VERSION,
    ai::{AiJob, ModelResult},
    simulation::{Actor, Command, Phase, State},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Identity {
    transport_version: u32,
    stream_id: String,
    domain_schema: u32,
    ruleset: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    transport_version: u32,
    stream_id: String,
    request_sha256: String,
    outcome: Box<serde_json::value::RawValue>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
enum Outcome {
    Result(ModelResult),
    Unavailable,
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read(path: &Path, max: u64) -> Result<Vec<u8>, StoreError> {
    let mut bytes = Vec::new();
    File::open(path)?.take(max + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}
pub(crate) fn publish_identity(spool: &Path, stream_id: &str) -> Result<(), StoreError> {
    let identity = Identity {
        transport_version: 1,
        stream_id: stream_id.into(),
        domain_schema: SCHEMA_VERSION,
        ruleset: RULESET.into(),
    };
    let path = spool.join("transport.json");
    if path.exists() {
        let bytes = read(&path, 1024)?;
        if bytes.len() > 1024
            || serde_json::from_slice::<Identity>(&bytes).ok().as_ref() != Some(&identity)
        {
            return Err(StoreError::Incompatible);
        }
        return Ok(());
    }
    let pending = spool.join("transport.pending");
    let mut file = File::create(&pending)?;
    file.write_all(&serde_json::to_vec(&identity)?)?;
    file.sync_all()?;
    fs::rename(pending, path)?;
    File::open(spool)?.sync_all()?;
    Ok(())
}
pub(crate) fn hold(state: &State, job: &AiJob) -> bool {
    if job.prompt_version == game_core::training::TACTIC_VERSION {
        return state.training.as_ref().is_some_and(|t| {
            t.stage == game_core::training::Stage::RivalTurn
                && job.observation.training_turn == Some(t.turn_id)
                && (state.paused || t.thinking_ticks < game_core::training::THINK_MIN_TICKS)
        });
    }
    job.scheduled_tick
        .is_some_and(|due| due == state.next_rival_tick)
        && state.phase == Phase::Dueling
        && (state.paused || state.tick < job.scheduled_tick.unwrap())
}
pub(crate) fn receive(
    authority: &mut LocalAuthority,
    spool: &Path,
    job: &AiJob,
) -> Result<(), StoreError> {
    let path = spool.join(format!("{}.{}.bridge.json", authority.stream_id(), job.id));
    if !path.exists() {
        return Ok(());
    }
    let rejected = spool.join(format!(
        "{}.{}.bridge-rejected.json",
        authority.stream_id(),
        job.id
    ));
    let bytes = read(&path, 66_048)?;
    let envelope = (bytes.len() <= 66_048)
        .then(|| serde_json::from_slice::<Envelope>(&bytes).ok())
        .flatten();
    let valid = envelope.filter(|e| {
        e.transport_version == 1
            && e.stream_id == authority.stream_id()
            && e.request_sha256 == digest(&serde_json::to_vec(job).expect("finite job"))
    });
    let Some(envelope) = valid else {
        // A delayed previous-save transport cannot retire a fresh job with the same number.
        fs::rename(&path, &rejected)?;
        return Ok(());
    };
    // Check a readable result ID even when the rest of its typed payload is malformed.
    let raw = serde_json::from_str::<serde_json::Value>(envelope.outcome.get()).ok();
    let wrong_job = raw
        .as_ref()
        .and_then(|value| value.get("Result"))
        .and_then(|result| result.get("job_id"))
        .and_then(serde_json::Value::as_u64)
        .is_some_and(|id| id != job.id);
    if wrong_job {
        fs::rename(&path, &rejected)?;
        return Ok(());
    }
    let outcome = serde_json::from_str::<Outcome>(envelope.outcome.get());
    let Ok(outcome) = outcome else {
        authority.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
        fs::rename(&path, &rejected)?;
        return Ok(());
    };
    match outcome {
        Outcome::Unavailable => {
            authority.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
        }
        Outcome::Result(result) => {
            if !result.valid_for(job) {
                authority.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
                fs::rename(&path, &rejected)?;
                return Ok(());
            }
            if hold(authority.state(), job) {
                return Ok(());
            }
            match authority.command(Actor::System, Command::CompleteAi { result }) {
                Ok(_) => {}
                Err(StoreError::Command(_)) => {
                    authority.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
                    fs::rename(&path, &rejected)?;
                }
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}
