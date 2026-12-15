//! Own only the child process handle; provider secrets are never read here.
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

#[derive(Default)]
pub(super) struct ModelWorker {
    child: Option<Child>,
    status: Option<PathBuf>,
    pid: u32,
    last: Value,
}
impl ModelWorker {
    pub fn start(&mut self, executable: &Path, config: &Path, spool: &Path) -> std::io::Result<()> {
        self.poll();
        if self.child.is_some() {
            return Err(std::io::Error::other("Model worker is already running"));
        }
        self.stop();
        fs::create_dir_all(spool)?;
        let status = spool.join(format!("app-worker-{}.json", std::process::id()));
        let _ = fs::remove_file(&status);
        let child = Command::new(executable)
            .env_clear()
            .args(["--managed"])
            .arg(spool)
            .arg(config)
            .arg(&status)
            .arg(std::process::id().to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        self.pid = child.id();
        self.child = Some(child);
        self.status = Some(status);
        self.last = json!({"state":"starting","message":"Starting model worker…"});
        Ok(())
    }
    pub fn poll(&mut self) -> Value {
        if self.child.is_some()
            && let Some(path) = &self.status
        {
            let mut bytes = Vec::new();
            if File::open(path)
                .and_then(|file| file.take(16385).read_to_end(&mut bytes))
                .is_ok()
                && bytes.len() <= 16384
                && let Ok(value) = serde_json::from_slice::<Value>(&bytes)
                && value["version"] == 1
                && value["pid"] == self.pid
            {
                self.last = value;
            }
        }
        if self
            .child
            .as_mut()
            .is_some_and(|child| child.try_wait().is_err())
        {
            self.stop();
            self.last = json!({"state":"stopped","message":"Cannot monitor the model worker; reconnect to start a new owned session."});
        }
        if self
            .child
            .as_mut()
            .is_some_and(|child| matches!(child.try_wait(), Ok(Some(_))))
        {
            self.child = None;
            if matches!(self.last["state"].as_str(), Some("ready" | "starting")) {
                self.last = json!({"state":"stopped","message":"Model worker stopped; reconnect or continue with scripted play."});
            }
        }
        self.last.clone()
    }
    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(path) = self.status.take() {
            let _ = fs::remove_file(path);
        }
        self.last = Value::Null;
    }
}
impl Drop for ModelWorker {
    fn drop(&mut self) {
        self.stop();
    }
}
