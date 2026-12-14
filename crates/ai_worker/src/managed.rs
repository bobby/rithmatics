//! App-owned worker sessions. Only this process reads the private provider file.
use crate::{
    HttpProvider, WorkerError,
    config::Config,
    spool::{Limits, Spool, SpoolError},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SETTINGS: &[&str] = &[
    "SUBQ_API_KEY",
    "RITHMATICS_LLM_PROFILE",
    "RITHMATICS_LLM_URL",
    "RITHMATICS_LLM_MODEL",
    "RITHMATICS_LLM_API_KEY",
    "RITHMATICS_LLM_PROVIDER_ID",
    "RITHMATICS_TACTIC_PROVIDER",
    "RITHMATICS_REVIEW_PROVIDER",
    "RITHMATICS_REVIEW_MODEL",
    "RITHMATICS_LLM_JSON_MODE",
    "TYPESAFE_ENDPOINT",
    "TYPESAFE_MODEL",
    "TYPESAFE_API_KEY",
    "TYPESAFE_PROVIDER_ID",
];

fn read_config(path: &Path) -> Result<Config> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() {
        return Err("AI settings must be a regular private file".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err("AI settings must have user-only permissions (chmod 600)".into());
        }
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(16_385).read_to_end(&mut bytes)?;
    if bytes.len() > 16_384 {
        return Err("AI settings are too large".into());
    }
    let mut settings: BTreeMap<String, String> = serde_json::from_slice(&bytes)
        .map_err(|_| "AI settings must be a JSON object containing string values")?;
    if settings
        .keys()
        .any(|name| !SETTINGS.contains(&name.as_str()))
    {
        return Err("Unknown AI setting; only provider settings belong in this file".into());
    }
    if let Some(key) = settings.remove("SUBQ_API_KEY") {
        for (name, value) in [
            ("RITHMATICS_LLM_PROFILE", "experimental-subq-v1"),
            (
                "RITHMATICS_LLM_URL",
                "https://api.subq.ai/v1/chat/completions",
            ),
            ("RITHMATICS_LLM_MODEL", "subq-savant-1.4"),
            ("RITHMATICS_LLM_PROVIDER_ID", "subq"),
            ("RITHMATICS_LLM_API_KEY", key.as_str()),
            ("TYPESAFE_ENDPOINT", "https://api.subq.ai/v1/systemone"),
            ("TYPESAFE_MODEL", "subq-snap-1.3"),
            ("TYPESAFE_PROVIDER_ID", "subq"),
            ("TYPESAFE_API_KEY", key.as_str()),
            ("RITHMATICS_TACTIC_PROVIDER", "typesafe"),
            ("RITHMATICS_REVIEW_PROVIDER", "typesafe"),
            ("RITHMATICS_LLM_JSON_MODE", "schema"),
        ] {
            settings.entry(name.into()).or_insert_with(|| value.into());
        }
    }
    let config = Config::read(|name| settings.get(name).cloned())?;
    if matches!(config.tactics, crate::config::TacticSource::Typesafe) && config.choice.is_none() {
        return Err(WorkerError::Missing("TYPESAFE_MODEL for configured model tactics").into());
    }
    if config.chat.is_none() {
        return Err(WorkerError::Missing("RITHMATICS_LLM_URL for dialogue and review").into());
    }
    Ok(config)
}

fn status(path: &Path, state: &str, message: &str, models: Value) -> Result<()> {
    let bytes = serde_json::to_vec(
        &json!({"version":1,"pid":std::process::id(),"state":state,"message":message,"models":models}),
    )?;
    let pending = path.with_extension("pending");
    fs::write(&pending, bytes)?;
    fs::rename(pending, path)?;
    Ok(())
}

fn parent_alive(parent: u32) -> bool {
    #[cfg(unix)]
    {
        // SAFETY: getppid has no arguments or memory access. Reparenting on death
        // avoids confusing an unrelated reused PID with the app that spawned us.
        parent > 1 && unsafe { libc::getppid() } as u32 == parent
    }
    #[cfg(not(unix))]
    {
        let _ = parent;
        false
    }
}

pub fn run(
    spool: impl AsRef<Path>,
    config: impl AsRef<Path>,
    output: impl AsRef<Path>,
    parent: u32,
) -> Result<()> {
    let output = output.as_ref();
    if !parent_alive(parent) {
        return Err("Managed worker must be spawned by its owning app".into());
    }
    let config = match read_config(config.as_ref()) {
        Ok(config) => config,
        Err(_) => {
            status(
                output,
                "configuration_required",
                "Configure private AI settings (models.json, mode 600); check endpoint/model settings.",
                Value::Null,
            )?;
            return Ok(());
        }
    };
    let models = json!({"dialogue":config.chat.as_ref().map(|e|e.model.as_str()),"tactics": match config.tactics { crate::config::TacticSource::Typesafe=>config.choice.as_ref().map(|e|e.model.as_str()), crate::config::TacticSource::Chat=>config.chat.as_ref().map(|e|e.model.as_str()) }});
    let provider = HttpProvider::configured(config)?;
    let mut spool = match Spool::open(spool, Limits::default()) {
        Ok(spool) => spool,
        Err(error) => {
            let (state, message) = if matches!(error, SpoolError::Locked) {
                (
                    "busy",
                    "Another worker owns this save; close it before reconnecting.",
                )
            } else {
                (
                    "storage_error",
                    "Cannot open the AI spool; resolve storage before reconnecting.",
                )
            };
            status(output, state, message, models)?;
            return Ok(());
        }
    };
    status(
        output,
        "ready",
        "Model worker ready; requests connect to the configured providers.",
        models.clone(),
    )?;
    let started = Instant::now();
    while parent_alive(parent) {
        if spool.run_pass_while(&provider, || {
            parent_alive(parent) && started.elapsed() < Duration::from_secs(3600)
        })? {
            status(
                output,
                "budget_exhausted",
                "The save's 24-call model limit is exhausted. Scripted play remains available.",
                models,
            )?;
            return Ok(());
        }
        if started.elapsed() >= Duration::from_secs(3600) {
            status(
                output,
                "stopped",
                "Worker reached its one-hour session limit; reconnect to continue within the existing budget.",
                models,
            )?;
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configuration_expansion_is_private_and_unknown_keys_are_rejected() {
        use std::os::unix::fs::PermissionsExt;
        let path =
            std::env::temp_dir().join(format!("rithmatics-managed-config-{}", std::process::id()));
        fs::write(&path, r#"{"SUBQ_API_KEY":"test-private-key"}"#).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let config = read_config(&path).unwrap();
        assert_eq!(config.chat.unwrap().model, "subq-savant-1.4");
        assert_eq!(config.choice.unwrap().model, "subq-snap-1.3");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(read_config(&path).is_err());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        for text in [
            r#"{"SUBQ_API_KEY":"x","AWS_PROFILE":"private"}"#,
            r#"{"SUBQ_API_KEY":42}"#,
            r#"{"SUBQ_API_KEY":""}"#,
        ] {
            fs::write(&path, text).unwrap();
            assert!(read_config(&path).is_err());
        }
        fs::write(&path,r#"{"RITHMATICS_LLM_URL":"http://127.0.0.1:9/chat","RITHMATICS_LLM_MODEL":"mock","RITHMATICS_LLM_API_KEY":"private","RITHMATICS_LLM_PROVIDER_ID":"mock"}"#).unwrap();
        assert!(read_config(&path).is_err());
        fs::write(&path,r#"{"RITHMATICS_LLM_URL":"http://127.0.0.1:9/chat","RITHMATICS_LLM_MODEL":"mock","RITHMATICS_LLM_API_KEY":"private","RITHMATICS_LLM_PROVIDER_ID":"mock","RITHMATICS_TACTIC_PROVIDER":"chat"}"#).unwrap();
        assert!(read_config(&path).is_ok());
        fs::remove_file(path).unwrap();
    }
}
