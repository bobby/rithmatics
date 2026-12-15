use ai_worker::{Provider, WorkerError, spool::*};
use game_core::{ai::*, simulation::State};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

struct Failure(Cell<u32>);
impl Provider for Failure {
    fn evaluate(&self, _: &AiJob) -> Result<ModelResult, WorkerError> {
        self.0.set(self.0.get() + 1);
        Err(WorkerError::Invalid)
    }
}
struct Success(Cell<u32>);
impl Provider for Success {
    fn evaluate(&self, job: &AiJob) -> Result<ModelResult, WorkerError> {
        self.0.set(self.0.get() + 1);
        Ok(ModelResult {
            provider_id: Some("synthetic-test".into()),
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "fixture".into(),
            review_judgments: None,
            response_hash: "a".repeat(64),
            input_tokens: 1,
            output_tokens: 1,
            output: ModelOutput::Dialogue {
                text: "A fixture, with no live inference.".into(),
            },
        })
    }
}
fn directory(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("rithmatics-worker-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}
fn queue(path: &Path, id: u64) {
    let job = AiJob {
        id,
        kind: JobKind::Dialogue,
        prompt_version: PROMPT_VERSION.into(),
        scheduled_tick: None,
        proposal: None,
        revision: None,
        observation: State::default().rival_observation(),
    };
    fs::write(
        path.join(format!("{id}.request.json")),
        serde_json::to_vec(&job).unwrap(),
    )
    .unwrap();
}

#[test]
fn new_provider_executions_cannot_publish_anonymous_results() {
    struct Anonymous(Success);
    impl Provider for Anonymous {
        fn evaluate(&self, job: &AiJob) -> Result<ModelResult, WorkerError> {
            let mut result = self.0.evaluate(job)?;
            result.provider_id = None;
            Ok(result)
        }
    }
    let dir = directory("anonymous-result");
    queue(&dir, 1);
    let provider = Anonymous(Success(Cell::new(0)));
    let mut spool = Spool::open(
        &dir,
        Limits {
            calls: 1,
            attempts_per_job: 1,
        },
    )
    .unwrap();
    assert!(spool.run_pass(&provider).unwrap());
    assert_eq!(provider.0.0.get(), 1);
    assert!(!dir.join("1.result.json").exists());
    assert!(dir.join("1.failure.json").exists());
    drop(spool);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ready_tactics_precede_dialogue_and_review_in_the_same_pass() {
    struct Order(std::cell::RefCell<Vec<u64>>);
    impl Provider for Order {
        fn evaluate(&self, job: &AiJob) -> Result<ModelResult, WorkerError> {
            self.0.borrow_mut().push(job.id);
            Err(WorkerError::Transport)
        }
    }
    let dir = directory("priority");
    for (id, kind) in [
        (1, JobKind::Dialogue),
        (2, JobKind::DialogueReview),
        (100, JobKind::Tactic),
    ] {
        queue(&dir, id);
        let path = dir.join(format!("{id}.request.json"));
        let mut job: AiJob = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        job.kind = kind;
        fs::write(path, serde_json::to_vec(&job).unwrap()).unwrap();
    }
    let provider = Order(std::cell::RefCell::new(Vec::new()));
    let mut spool = Spool::open(&dir, Limits::default()).unwrap();
    spool.run_pass(&provider).unwrap();
    assert_eq!(*provider.0.borrow(), vec![100, 1, 2]);
    let budget: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("budget.json")).unwrap()).unwrap();
    assert_eq!(
        budget["calls"], 3,
        "each actual provider invocation has a prior durable reservation"
    );
    drop(spool);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_failure_on_the_last_total_call_always_writes_a_terminal_marker() {
    let dir = directory("last-call");
    queue(&dir, 1);
    queue(&dir, 2);
    fs::write(dir.join("budget.json"), br#"{"calls":23,"attempts":{}}"#).unwrap();
    let provider = Failure(Cell::new(0));
    let mut spool = Spool::open(&dir, Limits::default()).unwrap();
    assert!(spool.run_pass(&provider).unwrap());
    assert_eq!(provider.0.get(), 1);
    assert!(dir.join("1.failure.json").exists());
    assert!(dir.join("2.failure.json").exists());
    assert!(spool.run_pass(&provider).unwrap());
    assert_eq!(
        provider.0.get(),
        1,
        "durable call cap prevents further provider use"
    );
    drop(spool);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn retries_are_bounded_and_cancelled_or_completed_jobs_are_not_sent_again() {
    let dir = directory("retries");
    queue(&dir, 1);
    let provider = Failure(Cell::new(0));
    let mut spool = Spool::open(&dir, Limits::default()).unwrap();
    for _ in 0..3 {
        spool.run_pass(&provider).unwrap();
    }
    assert_eq!(provider.0.get(), 2);
    assert!(dir.join("1.failure.json").exists());
    queue(&dir, 2);
    fs::write(dir.join("2.cancelled.json"), b"{}").unwrap();
    let success = Success(Cell::new(0));
    queue(&dir, 3);
    spool.run_pass(&success).unwrap();
    spool.run_pass(&success).unwrap();
    assert_eq!(success.0.get(), 1);
    assert!(!dir.join("2.result.json").exists());
    assert!(dir.join("3.result.json").exists());
    drop(spool);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn child_holds_worker_lock_until_killed() {
    let Some(dir) = std::env::var_os("RITHMATICS_WORKER_CRASH_DIR") else {
        return;
    };
    let spool = Spool::open(&dir, Limits::default()).unwrap();
    fs::write(Path::new(&dir).join("ready"), b"ready").unwrap();
    std::thread::sleep(Duration::from_secs(30));
    drop(spool);
}

#[test]
fn a_killed_worker_can_restart_without_deleting_lock_files() {
    let dir = directory("crash");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_holds_worker_lock_until_killed"])
        .env("RITHMATICS_WORKER_CRASH_DIR", &dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !dir.join("ready").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let ready = dir.join("ready").exists();
    let locked = matches!(
        Spool::open(&dir, Limits::default()),
        Err(SpoolError::Locked)
    );
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(ready && locked);
    drop(Spool::open(&dir, Limits::default()).unwrap());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_ownership_is_checked_before_each_attempt_without_spending_cancelled_work() {
    let path = directory("owner-check");
    queue(&path, 1);
    queue(&path, 2);
    let provider = Success(Cell::new(0));
    let mut spool = Spool::open(&path, Limits::default()).unwrap();
    spool
        .run_pass_while(&provider, || provider.0.get() < 1)
        .unwrap();
    assert_eq!(provider.0.get(), 1);
    assert!(path.join("1.result.json").exists());
    assert!(!path.join("2.result.json").exists());
    let budget: serde_json::Value =
        serde_json::from_slice(&fs::read(path.join("budget.json")).unwrap()).unwrap();
    assert_eq!(budget["calls"], 1);
    spool.run_pass_while(&provider, || false).unwrap();
    assert_eq!(provider.0.get(), 1);
    spool.run_pass(&provider).unwrap();
    assert_eq!(provider.0.get(), 2);
}
