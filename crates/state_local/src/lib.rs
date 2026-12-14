//! Single-writer local authority. A transaction becomes visible only after its journal is durable.
mod ai_transport;
mod storage;
use game_core::ai::ModelResult;
use game_core::{RULESET, SCHEMA_VERSION, simulation::*};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions, TryLockError},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use storage::{CHECKPOINT_BATCHES, Manifest};
pub use storage::{RecoveryInfo, SnapshotCursor};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Command(#[from] CommandError),
    #[error("Journal schema/ruleset or event sequence is incompatible.")]
    Incompatible,
    #[error("Command ID was already used for a different request.")]
    IdCollision,
    #[error("Another writer is using this journal.")]
    Locked,
    #[error("Journal exceeds the local size limit; archive/compact it before continuing.")]
    JournalLimit,
    #[error("Stored history or checkpoint checksum is invalid.")]
    Corrupt,
    #[error("Save commit outcome is uncertain; close and reopen before issuing more commands: {0}")]
    CommitUncertain(std::io::Error),
    #[error("Close and reopen this authority after the uncertain save commit.")]
    RecoveryRequired,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    pub request: Request,
    pub first_sequence: u64,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BreachReview {
    pub cause: &'static str,
    pub actor: Actor,
    pub arc: usize,
    pub tick: u64,
    pub before_resistance: f32,
    pub damage: f32,
    pub geometric_quality: f32,
    pub material: f32,
    pub support: f32,
    pub impact_point: game_core::Vec2,
    pub before: State,
    pub after: State,
}

/// Metadata derived from accepted history; event sequence is independent of command count.
#[derive(Serialize)]
pub struct EventEnvelope<'a> {
    pub stream_id: &'a str,
    pub sequence: u64,
    pub logical_tick: u64,
    pub encounter: u32,
    pub schema_version: u32,
    pub ruleset: &'a str,
    pub causation_id: u64,
    pub causation_actor: Actor,
    pub event: &'a Event,
}

/// Keep the lock for the entire authority lifetime; never overwrite a competing writer's file.
pub struct LocalAuthority {
    state: State,
    journal: Manifest,
    history: Vec<Batch>,
    receipts: BTreeMap<u64, usize>,
    legacy_backup: Option<Vec<u8>>,
    recovery: RecoveryInfo,
    recovery_required: bool,
    path: Option<PathBuf>,
    _lock: Option<File>,
}

impl Drop for LocalAuthority {
    fn drop(&mut self) {
        // Forked descendants can briefly retain the open-file description until exec.
        // Release logical ownership now, rather than waiting for every duplicate to close.
        if let Some(lock) = &self._lock {
            let _ = File::unlock(lock);
        }
    }
}

/// Validate each root against its exact journal prefix, including roots inside snapshots.
/// Incremental, bounded working memory; no provider calls or core filesystem dependency.
fn verify_campaign_history(history: &[Batch]) -> Result<(), StoreError> {
    if !history
        .iter()
        .any(|b| b.request.command.proposed_campaign_memory().is_some())
    {
        return Ok(());
    }
    let mut summary =
        game_core::memory::RivalMemorySummary::from_accepted_events(std::iter::empty());
    for batch in history {
        if let Some(memory) = batch.request.command.proposed_campaign_memory()
            && memory != &summary
        {
            return Err(StoreError::Corrupt);
        }
        for event in &batch.events {
            summary.observe_accepted_event(event);
        }
    }
    Ok(())
}

impl Default for LocalAuthority {
    fn default() -> Self {
        Self::memory()
    }
}

impl LocalAuthority {
    pub fn memory() -> Self {
        Self {
            state: State::default(),
            journal: Manifest::new(),
            history: Vec::new(),
            receipts: BTreeMap::new(),
            legacy_backup: None,
            recovery: RecoveryInfo {
                source_format: storage::FORMAT_VERSION,
                restored_checkpoint: None,
                replayed_batches: 0,
            },
            recovery_required: false,
            path: None,
            _lock: None,
        }
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::open_mode(path.as_ref(), false)
    }

    /// Audit/import callers must never turn a missing history into an empty successful load.
    pub fn open_existing(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::open_mode(path.as_ref(), true)
    }

    fn open_mode(path: &Path, require_existing: bool) -> Result<Self, StoreError> {
        let path = path.to_path_buf();
        if path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|suffix| {
                suffix.eq_ignore_ascii_case("lock") || suffix.eq_ignore_ascii_case("pending")
            })
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "History paths may not use reserved .lock or .pending suffixes.",
            )
            .into());
        }
        if require_existing {
            if !fs::metadata(&path)?.is_file() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "History path is not a regular file.",
                )
                .into());
            }
        } else if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => StoreError::Locked,
            TryLockError::Error(error) => StoreError::Io(error),
        })?;
        let mut authority = Self::memory();
        authority._lock = Some(lock);
        authority.path = Some(path.clone());
        if require_existing || path.exists() {
            let opened = storage::open(&path)?;
            verify_campaign_history(&opened.history)?;
            authority.state = opened.state;
            authority.journal = opened.manifest;
            authority.history = opened.history;
            authority.receipts = authority
                .history
                .iter()
                .enumerate()
                .map(|(index, batch)| (batch.request.id, index))
                .collect();
            authority.legacy_backup = opened.legacy_backup;
            authority.recovery = opened.recovery;
        }
        Ok(authority)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Mirror the durable outbox to a local sidecar. Files are transport, not domain truth.
    /// Never called inside core logic; accepted worker results become recorded commands/events.
    pub fn sync_ai(&mut self, spool: &Path) -> Result<(), StoreError> {
        if self.recovery_required {
            return Err(StoreError::RecoveryRequired);
        }
        fs::create_dir_all(spool)?;
        ai_transport::publish_identity(spool, &self.journal.stream_id)?;
        for entry in fs::read_dir(spool)? {
            let entry = entry?;
            let name = entry.file_name();
            if let Some(id) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".request.json"))
                .and_then(|n| n.parse::<u64>().ok())
                && !self.state.pending_ai.iter().any(|job| job.id == id)
            {
                fs::write(spool.join(format!("{id}.cancelled.json")), b"{}")?;
                fs::remove_file(entry.path())?;
            }
        }
        let jobs = self.state.pending_ai.clone();
        for job in jobs {
            ai_transport::receive(self, spool, &job)?;
            if !self
                .state
                .pending_ai
                .iter()
                .any(|pending| pending.id == job.id)
            {
                continue;
            }
            if spool.join(format!("{}.failure.json", job.id)).exists() {
                self.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
                continue;
            }
            let request_path = spool.join(format!("{}.request.json", job.id));
            if !request_path.exists() {
                let pending = request_path.with_extension("pending");
                let mut file = File::create(&pending)?;
                file.write_all(&serde_json::to_vec(&job)?)?;
                file.sync_all()?;
                fs::rename(pending, &request_path)?;
            }
            let result_path = spool.join(format!("{}.result.json", job.id));
            if result_path.exists() {
                // Ready scheduled proposals wait for their pinned turn (and a resumed clock).
                // A changed/ended turn is not held: completion will reject and retire it.
                if ai_transport::hold(&self.state, &job) {
                    continue;
                }
                let mut bytes = Vec::new();
                File::open(&result_path)?
                    .take(65_537)
                    .read_to_end(&mut bytes)?;
                let parsed = if bytes.len() <= 65_536 {
                    serde_json::from_slice::<ModelResult>(&bytes).ok()
                } else {
                    None
                }
                .filter(|result| result.job_id == job.id);
                let accepted = match parsed {
                    Some(result) => {
                        match self.command(Actor::System, Command::CompleteAi { result }) {
                            Ok(_) => true,
                            Err(StoreError::Command(_)) => false,
                            Err(error) => return Err(error),
                        }
                    }
                    None => false,
                };
                if !accepted {
                    self.command(Actor::System, Command::ExpireAi { job_id: job.id })?;
                    fs::rename(
                        &result_path,
                        spool.join(format!("{}.rejected.json", job.id)),
                    )?;
                }
                // Successful result remains as an immutable local artifact. Pending job is removed by the event.
            }
        }
        Ok(())
    }
    /// Bounded public projection over full history, including immutable archived segments.
    pub fn rival_memory_summary(&self) -> game_core::memory::RivalMemorySummary {
        game_core::memory::RivalMemorySummary::from_accepted_events(
            self.history.iter().flat_map(|batch| &batch.events),
        )
    }

    pub fn batches(&self) -> &[Batch] {
        &self.history
    }

    /// Pure event replay for the learning view. Never invokes models or changes live state.
    pub fn last_breach_review(&self) -> Option<BreachReview> {
        let mut replay = State::default();
        let mut last_damage = None;
        let mut review = None;
        for event in self.history.iter().flat_map(|batch| &batch.events) {
            if let Event::ArcDamaged { actor, arc, damage } = event {
                last_damage = Some((replay.clone(), *actor, *arc, *damage, "impact"));
            } else if let Event::BindingJunctionWeakenedV1 { arc } = event {
                let capacity = replay.player.defense.as_ref()?.arcs[*arc].capacity();
                last_damage = Some((
                    replay.clone(),
                    Actor::Player,
                    *arc,
                    capacity * 0.5,
                    "junction",
                ));
            }
            replay.apply(event);
            if let Event::EncounterEnded {
                player_won,
                breached_arc,
            } = event
                && let Some((before, actor, arc, damage, cause)) = last_damage.take()
                && arc == *breached_arc
                && (actor == Actor::Rival) == *player_won
            {
                let defense = match actor {
                    Actor::Player => before.player.defense.as_ref(),
                    _ => before.rival.defense.as_ref(),
                }?;
                let local = &defense.arcs[arc];
                review = Some(BreachReview {
                    cause,
                    actor,
                    arc,
                    tick: replay.tick,
                    before_resistance: local.remaining(),
                    damage,
                    geometric_quality: local.quality,
                    material: local.material,
                    support: local.support,
                    impact_point: defense.point_on_arc(arc),
                    after: replay.clone(),
                    before,
                });
            }
        }
        review
    }
    pub fn next_command_id(&self) -> u64 {
        self.receipts.last_key_value().map_or(0, |(id, _)| *id) + 1
    }

    pub fn stream_id(&self) -> &str {
        &self.journal.stream_id
    }
    pub fn checkpoint_cursor(&self) -> Option<SnapshotCursor> {
        self.journal.cursor()
    }
    pub fn recovery_info(&self) -> &RecoveryInfo {
        &self.recovery
    }

    pub fn event_envelopes(&self) -> impl Iterator<Item = EventEnvelope<'_>> {
        self.history
            .iter()
            .flat_map(|batch| {
                batch
                    .events
                    .iter()
                    .enumerate()
                    .map(move |(index, event)| (batch, index, event))
            })
            .scan(State::default(), move |state, (batch, index, event)| {
                state.apply(event);
                Some(EventEnvelope {
                    stream_id: &self.journal.stream_id,
                    sequence: batch.first_sequence + index as u64,
                    logical_tick: state.tick,
                    encounter: state.encounter,
                    schema_version: SCHEMA_VERSION,
                    ruleset: RULESET,
                    causation_id: batch.request.id,
                    causation_actor: batch.request.actor,
                    event,
                })
            })
    }

    /// Expensive explicit audit: re-decide all history and compare the cached checkpoint and live projection.
    /// Accepted external results are commands; this never calls a model.
    pub fn verify_history(&self) -> Result<(), StoreError> {
        if self.recovery_required {
            return Err(StoreError::RecoveryRequired);
        }
        verify_campaign_history(&self.history)?;
        let mut replay = State::default();
        if let Some(snapshot) = &self.journal.snapshot
            && snapshot.cursor.batch_count == 0
            && snapshot.state != replay
        {
            return Err(StoreError::Corrupt);
        }
        for (index, batch) in self.history.iter().enumerate() {
            storage::decide_batch(&mut replay, batch)?;
            if let Some(snapshot) = &self.journal.snapshot
                && snapshot.cursor.batch_count == index as u64 + 1
                && snapshot.state != replay
            {
                return Err(StoreError::Corrupt);
            }
        }
        if replay != self.state {
            return Err(StoreError::Corrupt);
        }
        Ok(())
    }

    fn persist_manifest(
        &mut self,
        manifest: &Manifest,
        archives: &[storage::PendingArchive],
    ) -> Result<(), StoreError> {
        if let Some(path) = &self.path {
            match storage::commit(path, manifest, archives) {
                Err(error @ StoreError::CommitUncertain(_)) => {
                    self.recovery_required = true;
                    return Err(error);
                }
                result => result?,
            }
        }
        Ok(())
    }

    pub fn checkpoint(&mut self) -> Result<Option<SnapshotCursor>, StoreError> {
        if self.recovery_required {
            return Err(StoreError::RecoveryRequired);
        }
        let mut manifest = self.journal.clone();
        let Some(archive) = manifest.checkpoint(&self.state, self.legacy_backup.as_deref())? else {
            return Ok(manifest.cursor());
        };
        self.persist_manifest(&manifest, &[archive])?;
        self.journal = manifest;
        self.legacy_backup = None;
        Ok(self.journal.cursor())
    }

    pub fn execute(&mut self, request: Request) -> Result<Vec<Event>, StoreError> {
        if self.recovery_required {
            return Err(StoreError::RecoveryRequired);
        }
        if let Some(index) = self.receipts.get(&request.id) {
            let existing = &self.history[*index];
            return if existing.request == request {
                Ok(existing.events.clone())
            } else {
                Err(StoreError::IdCollision)
            };
        }
        if let Some(memory) = request.command.proposed_campaign_memory()
            && memory != &self.rival_memory_summary()
        {
            return Err(CommandError::Invalid(
                "campaign memory must match the complete accepted history".into(),
            )
            .into());
        }
        let events = self.state.decide(&request)?;
        let mut projected = self.state.clone();
        for event in &events {
            projected.apply(event);
        }
        let mut manifest = self.journal.clone();
        let mut archives = Vec::new();
        if let Some(legacy) = &self.legacy_backup
            && let Some(archive) = manifest.checkpoint(&self.state, Some(legacy))?
        {
            archives.push(archive);
        }
        let batch = Batch {
            first_sequence: self.state.revision + 1,
            request,
            events: events.clone(),
        };
        manifest.batches.push(batch.clone());
        if manifest.batches.len() >= CHECKPOINT_BATCHES
            && let Some(archive) = manifest.checkpoint(&projected, None)?
        {
            archives.push(archive);
        }
        self.persist_manifest(&manifest, &archives)?;
        self.receipts.insert(batch.request.id, self.history.len());
        self.history.push(batch);
        self.state = projected;
        self.journal = manifest;
        self.legacy_backup = None;
        Ok(events)
    }

    /// Shared orchestration for native clients and headless real-time evaluation.
    /// Retiring a failed job may be followed by one fallback action in the same poll.
    pub fn drive_rival(&mut self, models: bool) -> Result<Vec<Event>, StoreError> {
        let mut accepted = Vec::new();
        for _ in 0..2 {
            let next = if self.state.training.is_some() {
                game_core::training::next_command(&self.state, models)
            } else {
                game_core::ai::next_rival_command(&self.state, models)
            };
            let Some((actor, command)) = next else {
                break;
            };
            let retiring = matches!(command, Command::ExpireAi { .. });
            accepted.extend(self.command(actor, command)?);
            if !retiring {
                break;
            }
        }
        Ok(accepted)
    }

    pub fn command(&mut self, actor: Actor, command: Command) -> Result<Vec<Event>, StoreError> {
        self.execute(Request {
            id: self.next_command_id(),
            expected_revision: self.state.revision,
            actor,
            command,
        })
    }
}

#[cfg(test)]
mod journal_limits {
    use super::*;

    #[test]
    fn closing_the_authority_releases_its_lock_even_with_an_inherited_descriptor() {
        let directory =
            std::env::temp_dir().join(format!("rithmatics-inherited-lock-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("history.json");
        let mut first = LocalAuthority::open(&path).unwrap();
        first.command(Actor::Player, Command::Refill).unwrap();
        // A forked process briefly inherits this open-file description until exec.
        let inherited = first._lock.as_ref().unwrap().try_clone().unwrap();
        drop(first);
        let second = LocalAuthority::open(&path).unwrap();
        drop(inherited);
        assert!(matches!(
            LocalAuthority::open(&path),
            Err(StoreError::Locked)
        ));
        second.verify_history().unwrap();
        drop(second);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn indeterminate_commit_blocks_further_writes_until_reopen() {
        let directory =
            std::env::temp_dir().join(format!("rithmatics-uncertain-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("history.json");
        let mut authority = LocalAuthority::open(&path).unwrap();
        authority.command(Actor::Player, Command::Refill).unwrap();
        let before = authority.state().clone();
        storage::FAIL_COMMIT_SYNC.set(true);
        assert!(matches!(
            authority.command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::Circle,
                    points: vec![game_core::Vec2::ZERO, game_core::Vec2::X * 0.1],
                }
            ),
            Err(StoreError::CommitUncertain(_))
        ));
        assert_eq!(*authority.state(), before);
        assert!(matches!(
            authority.command(Actor::Player, Command::Refill),
            Err(StoreError::RecoveryRequired)
        ));
        assert!(matches!(
            authority.checkpoint(),
            Err(StoreError::RecoveryRequired)
        ));
        let spool = directory.join("spool");
        assert!(matches!(
            authority.sync_ai(&spool),
            Err(StoreError::RecoveryRequired)
        ));
        assert!(!spool.exists());
        assert!(matches!(
            authority.verify_history(),
            Err(StoreError::RecoveryRequired)
        ));
        drop(authority);
        let reopened = LocalAuthority::open(&path).unwrap();
        assert!(reopened.state().player.chalk < before.player.chalk);
        reopened.verify_history().unwrap();
        drop(reopened);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn oversize_transaction_preserves_the_last_readable_journal() {
        let path =
            std::env::temp_dir().join(format!("rithmatics-size-limit-{}.json", std::process::id()));
        let mut journal = LocalAuthority::memory().journal.clone();
        storage::commit(&path, &journal, &[]).unwrap();
        let saved = fs::read(&path).unwrap();
        journal.batches.push(Batch {
            request: Request {
                id: 1,
                expected_revision: 0,
                actor: Actor::System,
                command: Command::Advance { ticks: 1 },
            },
            first_sequence: 1,
            events: Vec::new(),
        });
        assert!(matches!(
            storage::commit_bounded(&path, &journal, &[], saved.len()),
            Err(StoreError::JournalLimit)
        ));
        assert_eq!(fs::read(&path).unwrap(), saved);
        drop(LocalAuthority::open(&path).unwrap());
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("lock")).unwrap();
    }
}

#[cfg(test)]
mod campaign_memory_audit_tests {
    use super::*;
    #[test]
    fn prefix_audit_rejects_noncanonical_memory_even_with_matching_live_counters() {
        for conversation in [false, true] {
            let mut a = LocalAuthority::memory();
            let memory = Box::new(a.rival_memory_summary());
            a.command(
                Actor::System,
                if conversation {
                    Command::QueueRivalConversationV1 { memory }
                } else {
                    Command::QueueCampaignDialogue { memory }
                },
            )
            .unwrap();
            verify_campaign_history(&a.history).unwrap();
            if let Command::QueueCampaignDialogue { memory }
            | Command::QueueRivalConversationV1 { memory } = &mut a.history[0].request.command
            {
                memory.last_breach = Some(game_core::memory::Sourced {
                    event_sequence: 0,
                    value: BreachLesson {
                        encounter: 1,
                        player_won: true,
                        breached_arc: 36,
                    },
                });
            }
            assert!(verify_campaign_history(&a.history).is_err());
            assert!(a.verify_history().is_err());
        }
    }
}
