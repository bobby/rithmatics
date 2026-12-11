//! Typed AI contracts. Provider credentials, HTTP and execution live outside the core.
use crate::simulation::{RivalObservation, Tactic};
use serde::{Deserialize, Serialize};

// Legacy QueueAi remains pinned so historical commands still re-decide identically.
pub const PROMPT_VERSION: &str = "sera-v2";
pub const CURRENT_PROMPT_VERSION: &str = "sera-v3";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobKind {
    Dialogue,
    Tactic,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AiJob {
    pub id: u64,
    pub kind: JobKind,
    pub prompt_version: String,
    pub observation: RivalObservation,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ModelOutput {
    Dialogue { text: String },
    Tactic { tactic: Tactic },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModelResult {
    pub job_id: u64,
    pub context_revision: u64,
    pub prompt_version: String,
    pub model: String,
    pub response_hash: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub output: ModelOutput,
}

impl ModelResult {
    pub fn valid_for(&self, job: &AiJob) -> bool {
        self.job_id == job.id
            && self.context_revision == job.observation.revision
            && self.prompt_version == job.prompt_version
            && !self.model.is_empty()
            && self.model.len() <= 160
            && self.response_hash.len() == 64
            && self.response_hash.bytes().all(|b| b.is_ascii_hexdigit())
            && match (&job.kind, &self.output) {
                (JobKind::Dialogue, ModelOutput::Dialogue { text }) => {
                    !text.trim().is_empty()
                        && text.chars().count() <= 600
                        && !text.chars().any(|c| c.is_control() && c != '\n')
                }
                (JobKind::Tactic, ModelOutput::Tactic { tactic }) => {
                    job.observation.legal_tactics.contains(tactic)
                }
                _ => false,
            }
    }
}
