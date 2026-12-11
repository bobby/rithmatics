//! Single-writer local authority. A transaction becomes visible only after its journal is durable.
use game_core::ai::ModelResult;
use game_core::{RULESET, SCHEMA_VERSION, simulation::*};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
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
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    pub request: Request,
    pub first_sequence: u64,
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BreachReview {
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

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Journal {
    schema_version: u32,
    ruleset: String,
    batches: Vec<Batch>,
}

/// Keep the lock for the entire authority lifetime; never overwrite a competing writer's file.
pub struct LocalAuthority {
    state: State,
    journal: Journal,
    path: Option<PathBuf>,
    lock: Option<PathBuf>,
}

impl Drop for LocalAuthority {
    fn drop(&mut self) {
        if let Some(path) = &self.lock {
            let _ = fs::remove_file(path);
        }
    }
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
            journal: Journal {
                schema_version: SCHEMA_VERSION,
                ruleset: RULESET.into(),
                batches: Vec::new(),
            },
            path: None,
            lock: None,
        }
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let lock = path.with_extension("lock");
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::AlreadyExists {
                    StoreError::Locked
                } else {
                    StoreError::Io(e)
                }
            })?;
        let mut authority = Self::memory();
        authority.lock = Some(lock);
        authority.path = Some(path.clone());
        if path.exists() {
            let mut bytes = Vec::new();
            File::open(&path)?
                .take(64 * 1024 * 1024)
                .read_to_end(&mut bytes)?;
            let journal: Journal = serde_json::from_slice(&bytes)?;
            if journal.schema_version != SCHEMA_VERSION || journal.ruleset != RULESET {
                return Err(StoreError::Incompatible);
            }
            for batch in &journal.batches {
                if batch.first_sequence != authority.state.revision + 1
                    || batch.request.expected_revision != authority.state.revision
                {
                    return Err(StoreError::Incompatible);
                }
                if authority
                    .journal
                    .batches
                    .iter()
                    .any(|b| b.request.id == batch.request.id)
                {
                    return Err(StoreError::Incompatible);
                }
                // Re-decide deterministic commands: corruption cannot underflow chalk or index invalid arcs.
                let expected = authority.state.decide(&batch.request)?;
                if expected != batch.events {
                    return Err(StoreError::Incompatible);
                }
                for event in &batch.events {
                    authority.state.apply(event);
                }
                authority.journal.batches.push(batch.clone());
            }
        }
        Ok(authority)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Mirror the durable outbox to a local sidecar. Files are transport, not domain truth.
    /// Never called inside core logic; accepted worker results become recorded commands/events.
    pub fn sync_ai(&mut self, spool: &Path) -> Result<(), StoreError> {
        fs::create_dir_all(spool)?;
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
                let mut bytes = Vec::new();
                File::open(&result_path)?
                    .take(65_537)
                    .read_to_end(&mut bytes)?;
                let parsed = if bytes.len() <= 65_536 {
                    serde_json::from_slice::<ModelResult>(&bytes).ok()
                } else {
                    None
                };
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
    pub fn batches(&self) -> &[Batch] {
        &self.journal.batches
    }

    /// Pure event replay for the learning view. Never invokes models or changes live state.
    pub fn last_breach_review(&self) -> Option<BreachReview> {
        let mut replay = State::default();
        let mut last_damage = None;
        let mut review = None;
        for event in self.journal.batches.iter().flat_map(|batch| &batch.events) {
            if let Event::ArcDamaged { actor, arc, damage } = event {
                last_damage = Some((replay.clone(), *actor, *arc, *damage));
            }
            replay.apply(event);
            if let Event::EncounterEnded {
                player_won,
                breached_arc,
            } = event
                && let Some((before, actor, arc, damage)) = last_damage.take()
                && arc == *breached_arc
                && (actor == Actor::Rival) == *player_won
            {
                let defense = match actor {
                    Actor::Player => before.player.defense.as_ref(),
                    _ => before.rival.defense.as_ref(),
                }?;
                let local = &defense.arcs[arc];
                review = Some(BreachReview {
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
        self.journal
            .batches
            .iter()
            .map(|b| b.request.id)
            .max()
            .unwrap_or(0)
            + 1
    }

    pub fn execute(&mut self, request: Request) -> Result<Vec<Event>, StoreError> {
        if let Some(existing) = self
            .journal
            .batches
            .iter()
            .find(|b| b.request.id == request.id)
        {
            return if existing.request == request {
                Ok(existing.events.clone())
            } else {
                Err(StoreError::IdCollision)
            };
        }
        let events = self.state.decide(&request)?;
        if events.is_empty() {
            return Ok(events);
        }
        let mut journal = self.journal.clone();
        journal.batches.push(Batch {
            first_sequence: self.state.revision + 1,
            request,
            events: events.clone(),
        });
        if let Some(path) = &self.path {
            persist(path, &journal)?;
        }
        for event in &events {
            self.state.apply(event);
        }
        self.journal = journal;
        Ok(events)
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

fn persist(path: &Path, journal: &Journal) -> Result<(), StoreError> {
    let temporary = path.with_extension("pending");
    let bytes = serde_json::to_vec(journal)?;
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        File::open(parent)?.sync_all()?;
    }
    Ok(())
}
