//! Single-writer durable job transport, independent of the concrete model provider.
use crate::{Provider, WorkerError};
use game_core::ai::AiJob;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions, TryLockError},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Clone, Copy)]
pub struct Limits {
    pub calls: u32,
    pub attempts_per_job: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            calls: 24,
            attempts_per_job: 2,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Budget {
    calls: u32,
    attempts: BTreeMap<u64, u32>,
}

#[derive(Debug, Error)]
pub enum SpoolError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Another model worker is using this spool.")]
    Locked,
    #[error("Worker limits must be positive.")]
    InvalidLimits,
}

pub struct Spool {
    directory: PathBuf,
    _lock: File,
    budget: Budget,
    limits: Limits,
}

impl Spool {
    pub fn open(directory: impl AsRef<Path>, limits: Limits) -> Result<Self, SpoolError> {
        if limits.calls == 0 || limits.attempts_per_job == 0 {
            return Err(SpoolError::InvalidLimits);
        }
        let directory = directory.as_ref().to_path_buf();
        fs::create_dir_all(&directory)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("worker.lock"))?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => SpoolError::Locked,
            TryLockError::Error(error) => SpoolError::Io(error),
        })?;
        let budget_path = directory.join("budget.json");
        let budget = if budget_path.exists() {
            serde_json::from_slice(&fs::read(&budget_path)?)?
        } else {
            Budget::default()
        };
        Ok(Self {
            directory,
            _lock: lock,
            budget,
            limits,
        })
    }

    /// Reserve calls before provider I/O, retire exhausted jobs, and return whether
    /// the spool's total budget is exhausted. Provider injection keeps failures testable offline.
    pub fn run_pass(&mut self, provider: &impl Provider) -> Result<bool, SpoolError> {
        self.run_pass_while(provider, || true)
    }

    /// Check session ownership before reserving each physical attempt.
    pub fn run_pass_while(
        &mut self,
        provider: &impl Provider,
        active: impl Fn() -> bool,
    ) -> Result<bool, SpoolError> {
        let mut requests: Vec<_> = fs::read_dir(&self.directory)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|path| path.to_string_lossy().ends_with(".request.json"))
            .collect();
        requests.sort();
        let mut jobs = Vec::new();
        for path in requests {
            let file = match File::open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            let mut bytes = Vec::new();
            file.take(32_769).read_to_end(&mut bytes)?;
            if bytes.len() > 32_768 {
                continue;
            }
            let job: AiJob = match serde_json::from_slice(&bytes) {
                Ok(job) => job,
                Err(_) => {
                    eprintln!("Ignoring malformed job file.");
                    continue;
                }
            };
            jobs.push((path, job));
        }
        // A review round trip must not jump ahead of a ready tactical request.
        jobs.sort_by_key(|(_, job)| (job.kind != game_core::ai::JobKind::Tactic, job.id));
        for (path, job) in jobs {
            if !active() {
                break;
            }
            let output = self.directory.join(format!("{}.result.json", job.id));
            let cancelled = self.directory.join(format!("{}.cancelled.json", job.id));
            if !path.exists() || cancelled.exists() || output.exists() {
                continue;
            }
            if self.exhausted(job.id) {
                self.fail(job.id, "worker request budget exhausted")?;
                continue;
            }
            self.budget.calls += 1;
            *self.budget.attempts.entry(job.id).or_default() += 1;
            atomic(&self.directory.join("budget.json"), &self.budget)?;
            match provider.evaluate(&job).and_then(|result| {
                if result.provider_id.is_some() && result.valid_for(&job) {
                    Ok(result)
                } else {
                    Err(WorkerError::Invalid)
                }
            }) {
                Ok(result) => {
                    if path.exists() && !cancelled.exists() {
                        atomic(&output, &result)?;
                        println!(
                            "Completed {:?} job {} (model {}, tokens {}+{})",
                            job.kind,
                            job.id,
                            result.model,
                            result.input_tokens,
                            result.output_tokens
                        );
                    }
                }
                Err(error) => {
                    eprintln!("Job {}: {error}", job.id);
                    if self.exhausted(job.id) {
                        self.fail(job.id, &error.to_string())?;
                    }
                }
            }
        }
        Ok(self.budget.calls >= self.limits.calls)
    }

    fn exhausted(&self, id: u64) -> bool {
        self.budget.calls >= self.limits.calls
            || self.budget.attempts.get(&id).copied().unwrap_or(0) >= self.limits.attempts_per_job
    }

    fn fail(&self, id: u64, error: &str) -> Result<(), SpoolError> {
        atomic(
            &self.directory.join(format!("{id}.failure.json")),
            &serde_json::json!({"error":error}),
        )
    }
}

fn atomic(path: &Path, value: &impl Serialize) -> Result<(), SpoolError> {
    let pending = path.with_extension("pending");
    let mut file = File::create(&pending)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.sync_all()?;
    fs::rename(pending, path)?;
    File::open(
        path.parent()
            .ok_or_else(|| std::io::Error::other("missing spool directory"))?,
    )?
    .sync_all()?;
    Ok(())
}
