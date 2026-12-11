use ai_worker::{HttpProvider, Provider};
use game_core::ai::AiJob;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Default, Serialize, Deserialize)]
struct Budget {
    calls: u32,
    attempts: BTreeMap<u64, u32>,
}

struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn atomic(path: &Path, value: &impl Serialize) -> Result<(), Box<dyn std::error::Error>> {
    let pending = path.with_extension("pending");
    let mut file = File::create(&pending)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.sync_all()?;
    fs::rename(pending, path)?;
    File::open(path.parent().ok_or("missing spool directory")?)?.sync_all()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 || !matches!(args[0].as_str(), "--once" | "--watch") {
        return Err("Usage: ai_worker --once|--watch SPOOL_DIRECTORY. Requires explicit provider environment; max 24 calls/spool and 2 attempts/job.".into());
    }
    let provider = HttpProvider::from_env()?;
    let spool = PathBuf::from(&args[1]);
    fs::create_dir_all(&spool)?;
    let lock_path = spool.join("worker.lock");
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&lock_path)?;
    let _lock = Lock(lock_path);
    let budget_path = spool.join("budget.json");
    let mut budget: Budget = if budget_path.exists() {
        serde_json::from_slice(&fs::read(&budget_path)?)?
    } else {
        Budget::default()
    };
    let started = Instant::now();
    loop {
        let mut requests: Vec<_> = fs::read_dir(&spool)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.to_string_lossy().ends_with(".request.json"))
            .collect();
        requests.sort();
        for path in requests {
            let mut bytes = Vec::new();
            let file = match File::open(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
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
            let output_path = spool.join(format!("{}.result.json", job.id));
            if !path.exists()
                || spool.join(format!("{}.cancelled.json", job.id)).exists()
                || output_path.exists()
            {
                continue;
            }
            if budget.calls >= 24 || budget.attempts.get(&job.id).copied().unwrap_or(0) >= 2 {
                atomic(
                    &spool.join(format!("{}.failure.json", job.id)),
                    &serde_json::json!({"error":"worker request budget exhausted"}),
                )?;
                continue;
            }
            budget.calls += 1;
            *budget.attempts.entry(job.id).or_default() += 1;
            // Reserve the request before network I/O; crashes cannot silently reset the budget.
            atomic(&budget_path, &budget)?;
            match provider.evaluate(&job) {
                Ok(result) => {
                    atomic(&output_path, &result)?;
                    println!(
                        "Completed {:?} job {} (model {}, tokens {}+{})",
                        job.kind, job.id, result.model, result.input_tokens, result.output_tokens
                    );
                }
                Err(error) => {
                    eprintln!("Job {}: {error}", job.id);
                    if budget.attempts.get(&job.id).copied().unwrap_or(0) >= 2 {
                        atomic(
                            &spool.join(format!("{}.failure.json", job.id)),
                            &serde_json::json!({"error": error.to_string()}),
                        )?;
                    }
                }
            }
        }
        if args[0] == "--once"
            || started.elapsed() > Duration::from_secs(3600)
            || budget.calls >= 24
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}
