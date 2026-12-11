//! Local checkpoint/segment container. Domain schema and storage format are independent.
use crate::{Batch, StoreError};
use game_core::{RULESET, SCHEMA_VERSION, simulation::State};
use serde::{Deserialize, Serialize};
use serde_json::value::{RawValue, to_raw_value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub const FORMAT_VERSION: u32 = 3;
pub const CHECKPOINT_BATCHES: usize = 128;
pub const MAX_HISTORY_BYTES: usize = 64 * 1024 * 1024;

#[cfg(test)]
thread_local! { pub(crate) static FAIL_COMMIT_SYNC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotCursor {
    pub batch_count: u64,
    pub event_sequence: u64,
    pub logical_tick: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct RecoveryInfo {
    pub source_format: u32,
    pub restored_checkpoint: Option<SnapshotCursor>,
    pub replayed_batches: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    version: u32,
    platform: String,
    pub cursor: SnapshotCursor,
    pub state: State,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum SegmentKind {
    LegacyV2,
    Current,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct SegmentRef {
    kind: SegmentKind,
    digest: String,
    bytes: usize,
    batches: usize,
}

#[derive(Clone)]
pub(crate) struct PendingArchive {
    reference: SegmentRef,
    bytes: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Manifest {
    protocol_version: u32,
    ruleset: String,
    pub stream_id: String,
    pub snapshot: Option<Snapshot>,
    segments: Vec<SegmentRef>,
    pub batches: Vec<Batch>,
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    schema_version: u32,
    checksum: String,
    payload: Box<RawValue>,
}

#[derive(Deserialize)]
struct Legacy {
    schema_version: u32,
    ruleset: String,
    batches: Vec<Batch>,
}

#[derive(Serialize, Deserialize)]
struct Segment {
    protocol_version: u32,
    ruleset: String,
    stream_id: String,
    first_batch: usize,
    start_revision: u64,
    batches: Vec<Batch>,
}

pub(crate) struct Opened {
    pub manifest: Manifest,
    pub history: Vec<Batch>,
    pub state: State,
    pub legacy_backup: Option<Vec<u8>>,
    pub recovery: RecoveryInfo,
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

impl Manifest {
    pub fn new() -> Self {
        // Storage identity only; it never influences a combat rule or simulation clock.
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nonce = format!(
            "{}:{}:{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        Self {
            protocol_version: SCHEMA_VERSION,
            ruleset: RULESET.into(),
            stream_id: digest(nonce.as_bytes()),
            snapshot: None,
            segments: Vec::new(),
            batches: Vec::new(),
        }
    }

    pub fn cursor(&self) -> Option<SnapshotCursor> {
        self.snapshot.as_ref().map(|s| s.cursor)
    }

    pub fn checkpoint(
        &mut self,
        state: &State,
        legacy: Option<&[u8]>,
    ) -> Result<Option<PendingArchive>, StoreError> {
        if self.batches.is_empty() && legacy.is_none() {
            return Ok(None);
        }
        let first_batch = self
            .snapshot
            .as_ref()
            .map_or(0, |s| s.cursor.batch_count as usize);
        let start_revision = self
            .snapshot
            .as_ref()
            .map_or(0, |s| s.cursor.event_sequence);
        let count = self.batches.len();
        let (kind, bytes) = match legacy {
            Some(bytes) => (SegmentKind::LegacyV2, bytes.to_vec()),
            None => (
                SegmentKind::Current,
                serde_json::to_vec(&Segment {
                    protocol_version: SCHEMA_VERSION,
                    ruleset: RULESET.into(),
                    stream_id: self.stream_id.clone(),
                    first_batch,
                    start_revision,
                    batches: self.batches.clone(),
                })?,
            ),
        };
        let reference = SegmentRef {
            kind,
            digest: digest(&bytes),
            bytes: bytes.len(),
            batches: count,
        };
        self.segments.push(reference.clone());
        self.snapshot = Some(Snapshot {
            version: 1,
            platform: platform(),
            cursor: SnapshotCursor {
                batch_count: (first_batch + count) as u64,
                event_sequence: state.revision,
                logical_tick: state.tick,
            },
            state: state.clone(),
        });
        self.batches.clear();
        Ok(Some(PendingArchive { reference, bytes }))
    }
}

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, StoreError> {
    let file = File::open(path)?;
    if file.metadata()?.len() > limit as u64 {
        return Err(StoreError::JournalLimit);
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(StoreError::JournalLimit);
    }
    Ok(bytes)
}

fn compatible(protocol: u32, ruleset: &str) -> Result<(), StoreError> {
    if protocol != SCHEMA_VERSION || ruleset != RULESET {
        return Err(StoreError::Incompatible);
    }
    Ok(())
}

fn validate_batch(
    batch: &Batch,
    revision: &mut u64,
    ids: &mut BTreeSet<u64>,
) -> Result<(), StoreError> {
    if batch.first_sequence != revision.checked_add(1).ok_or(StoreError::Incompatible)?
        || batch.request.expected_revision != *revision
        || !ids.insert(batch.request.id)
    {
        return Err(StoreError::Incompatible);
    }
    *revision = revision
        .checked_add(batch.events.len() as u64)
        .ok_or(StoreError::Incompatible)?;
    Ok(())
}

pub(crate) fn decide_batch(state: &mut State, batch: &Batch) -> Result<(), StoreError> {
    if state.decide(&batch.request)? != batch.events {
        return Err(StoreError::Incompatible);
    }
    for event in &batch.events {
        state.apply(event);
    }
    Ok(())
}

pub(crate) fn open(path: &Path) -> Result<Opened, StoreError> {
    let bytes = read_bounded(path, MAX_HISTORY_BYTES)?;
    #[derive(Deserialize)]
    struct Version {
        schema_version: u32,
    }
    let version: Version = serde_json::from_slice(&bytes)?;
    if version.schema_version == 2 {
        let legacy: Legacy = serde_json::from_slice(&bytes)?;
        compatible(legacy.schema_version, &legacy.ruleset)?;
        let mut state = State::default();
        let mut revision = 0;
        let mut ids = BTreeSet::new();
        for batch in &legacy.batches {
            validate_batch(batch, &mut revision, &mut ids)?;
            decide_batch(&mut state, batch)?;
        }
        let mut manifest = Manifest::new();
        let mut identity = Sha256::new();
        identity.update(b"rithmatics-legacy-v2-stream:");
        identity.update(&bytes);
        manifest.stream_id = format!("{:x}", identity.finalize());
        manifest.batches = legacy.batches.clone();
        let replayed_batches = legacy.batches.len();
        return Ok(Opened {
            manifest,
            history: legacy.batches,
            state,
            legacy_backup: Some(bytes),
            recovery: RecoveryInfo {
                source_format: SCHEMA_VERSION,
                restored_checkpoint: None,
                replayed_batches,
            },
        });
    }
    if version.schema_version != FORMAT_VERSION {
        return Err(StoreError::Incompatible);
    }
    let envelope: Envelope = serde_json::from_slice(&bytes)?;
    if digest(envelope.payload.get().as_bytes()) != envelope.checksum {
        return Err(StoreError::Corrupt);
    }
    let manifest: Manifest = serde_json::from_str(envelope.payload.get())?;
    compatible(manifest.protocol_version, &manifest.ruleset)?;
    if manifest.stream_id.len() != 64 || !manifest.stream_id.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(StoreError::Incompatible);
    }
    let mut remaining = MAX_HISTORY_BYTES - bytes.len();
    let mut history = Vec::new();
    let mut revision = 0;
    let mut ids = BTreeSet::new();
    for reference in &manifest.segments {
        let data = read_bounded(&segment_path(path, reference)?, remaining)?;
        remaining -= data.len();
        if data.len() != reference.bytes || digest(&data) != reference.digest {
            return Err(StoreError::Corrupt);
        }
        let batches = match reference.kind {
            SegmentKind::LegacyV2 => {
                if !history.is_empty() {
                    return Err(StoreError::Incompatible);
                }
                let legacy: Legacy = serde_json::from_slice(&data)?;
                compatible(legacy.schema_version, &legacy.ruleset)?;
                legacy.batches
            }
            SegmentKind::Current => {
                let segment: Segment = serde_json::from_slice(&data)?;
                compatible(segment.protocol_version, &segment.ruleset)?;
                if segment.stream_id != manifest.stream_id
                    || segment.first_batch != history.len()
                    || segment.start_revision != revision
                {
                    return Err(StoreError::Incompatible);
                }
                segment.batches
            }
        };
        if batches.len() != reference.batches {
            return Err(StoreError::Incompatible);
        }
        for batch in &batches {
            validate_batch(batch, &mut revision, &mut ids)?;
        }
        history.extend(batches);
    }
    let mut state = match &manifest.snapshot {
        Some(snapshot) => {
            compatible(snapshot.state.schema_version, &snapshot.state.ruleset)?;
            if snapshot.version != 1
                || snapshot.platform != platform()
                || snapshot.cursor.batch_count != history.len() as u64
                || snapshot.cursor.event_sequence != revision
                || snapshot.state.revision != revision
                || snapshot.cursor.logical_tick != snapshot.state.tick
            {
                return Err(StoreError::Incompatible);
            }
            snapshot.state.clone()
        }
        None if history.is_empty() => State::default(),
        None => return Err(StoreError::Incompatible),
    };
    for batch in &manifest.batches {
        validate_batch(batch, &mut revision, &mut ids)?;
        decide_batch(&mut state, batch)?;
        history.push(batch.clone());
    }
    let recovery = RecoveryInfo {
        source_format: FORMAT_VERSION,
        restored_checkpoint: manifest.cursor(),
        replayed_batches: manifest.batches.len(),
    };
    Ok(Opened {
        manifest,
        history,
        state,
        legacy_backup: None,
        recovery,
    })
}

fn history_dir(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".history");
    PathBuf::from(name)
}
fn segment_path(path: &Path, reference: &SegmentRef) -> Result<PathBuf, StoreError> {
    if reference.digest.len() != 64 || !reference.digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StoreError::Incompatible);
    }
    let prefix = match reference.kind {
        SegmentKind::LegacyV2 => "legacy-v2",
        SegmentKind::Current => "segment-v3",
    };
    Ok(history_dir(path).join(format!("{prefix}-{}.json", reference.digest)))
}

fn sync_parent(path: &Path) -> std::io::Result<()> {
    File::open(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new(".")),
    )?
    .sync_all()
}

pub(crate) fn commit(
    path: &Path,
    manifest: &Manifest,
    archives: &[PendingArchive],
) -> Result<(), StoreError> {
    commit_bounded(path, manifest, archives, MAX_HISTORY_BYTES)
}

pub(crate) fn commit_bounded(
    path: &Path,
    manifest: &Manifest,
    archives: &[PendingArchive],
    limit: usize,
) -> Result<(), StoreError> {
    let payload = to_raw_value(manifest)?;
    let envelope = Envelope {
        schema_version: FORMAT_VERSION,
        checksum: digest(payload.get().as_bytes()),
        payload,
    };
    let bytes = serde_json::to_vec(&envelope)?;
    let total = manifest
        .segments
        .iter()
        .try_fold(bytes.len(), |total, reference| {
            total.checked_add(reference.bytes)
        });
    if total.is_none_or(|total| total > limit) {
        return Err(StoreError::JournalLimit);
    }
    if !archives.is_empty() {
        fs::create_dir_all(history_dir(path))?;
        sync_parent(&history_dir(path))?;
    }
    for archive in archives {
        let destination = segment_path(path, &archive.reference)?;
        if destination.exists() {
            if read_bounded(&destination, archive.bytes.len())? != archive.bytes {
                return Err(StoreError::Corrupt);
            }
        } else {
            let temporary = destination.with_extension("pending");
            let mut file = File::create(&temporary)?;
            file.write_all(&archive.bytes)?;
            file.sync_all()?;
            fs::rename(&temporary, &destination)?;
        }
        File::open(&destination)?.sync_all()?;
        sync_parent(&destination)?;
    }
    let temporary = path.with_extension("pending");
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)?;
    // After rename, failure is indeterminate: refuse more writes until reopening.
    #[cfg(test)]
    if FAIL_COMMIT_SYNC.replace(false) {
        return Err(StoreError::CommitUncertain(std::io::Error::other(
            "injected directory sync failure",
        )));
    }
    sync_parent(path).map_err(StoreError::CommitUncertain)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::simulation::{Actor, Command, Request};

    #[test]
    fn retention_budget_includes_archives_before_writing_them() {
        let directory =
            std::env::temp_dir().join(format!("rithmatics-total-budget-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("history.json");
        let mut manifest = Manifest::new();
        commit(&path, &manifest, &[]).unwrap();
        let original = fs::read(&path).unwrap();
        manifest.batches.push(Batch {
            request: Request {
                id: 1,
                actor: Actor::System,
                expected_revision: 0,
                command: Command::Advance { ticks: 1 },
            },
            first_sequence: 1,
            events: Vec::new(),
        });
        let archive = manifest
            .checkpoint(&State::default(), None)
            .unwrap()
            .unwrap();
        let payload = to_raw_value(&manifest).unwrap();
        let envelope = Envelope {
            schema_version: FORMAT_VERSION,
            checksum: digest(payload.get().as_bytes()),
            payload,
        };
        let manifest_size = serde_json::to_vec(&envelope).unwrap().len();
        let limit = manifest_size + archive.bytes.len() - 1;
        assert!(matches!(
            commit_bounded(&path, &manifest, &[archive], limit),
            Err(StoreError::JournalLimit)
        ));
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!history_dir(&path).exists());
        fs::remove_dir_all(directory).unwrap();
    }
}
