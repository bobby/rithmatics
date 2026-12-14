//! Typed AI contracts. Provider credentials, HTTP and execution live outside the core.
use crate::dialogue::LessonId;
use crate::simulation::{Actor, Command, Phase, RivalObservation, RivalProfile, State, Tactic};
use serde::{Deserialize, Serialize};

// Legacy QueueAi remains pinned so historical commands still re-decide identically.
pub const PROMPT_VERSION: &str = "sera-v2";
pub const CURRENT_PROMPT_VERSION: &str = "sera-v3";
pub const COUNTERPLAY_PROMPT_VERSION: &str = "sera-v4";
pub const CURRENT_COUNTERPLAY_PROMPT_VERSION: &str = "sera-v5";
pub const TRAINING_TACTIC_VERSION: &str = "sera-training-tactic-v1";
pub const GUIDED_DIALOGUE_VERSION: &str = "sera-v6";
pub const REVIEWED_DIALOGUE_VERSION: &str = "sera-v7";
pub const DIALOGUE_REVIEW_VERSION: &str = "sera-review-v1";
pub const CURRENT_REVIEWED_DIALOGUE_VERSION: &str = "sera-v8";
pub const CURRENT_DIALOGUE_REVIEW_VERSION: &str = "sera-review-v2";

// Opt-in focused-evidence experiment; native default remains v8/review-v2.
pub const FOCUSED_REVIEWED_DIALOGUE_VERSION: &str = "sera-v9";
pub const FOCUSED_DIALOGUE_REVIEW_VERSION: &str = "sera-review-v3";

// Opt-in explicit speaker/addressee experiment; historical requests remain frozen.
pub const PERSPECTIVE_DIALOGUE_VERSION: &str = "sera-v10";
pub const PERSPECTIVE_REVIEW_VERSION: &str = "sera-review-v4";

// Opt-in visible-surface tactical context; legacy/native scheduling stays pinned.
pub const SPATIAL_TACTIC_VERSION: &str = "sera-v11";
// Lossless table encoding of the same visible slate, opt-in only.
pub const COMPACT_SPATIAL_TACTIC_VERSION: &str = "sera-v12";
pub const CONVERSATION_DIALOGUE_VERSION: &str = "sera-v16";
pub const CONVERSATION_REVIEW_VERSION: &str = "sera-review-v8";
pub const CAMPAIGN_DIALOGUE_VERSION: &str = "sera-v15";
pub const CAMPAIGN_REVIEW_VERSION: &str = "sera-review-v7";
pub const GROUNDED_DIALOGUE_VERSION: &str = "sera-v14";
pub const GROUNDED_REVIEW_VERSION: &str = "sera-review-v6";
pub const EVIDENCE_DIALOGUE_VERSION: &str = "sera-v13";
pub const EVIDENCE_REVIEW_VERSION: &str = "sera-review-v5";

pub fn spatial_tactic_version(version: &str) -> bool {
    [SPATIAL_TACTIC_VERSION, COMPACT_SPATIAL_TACTIC_VERSION].contains(&version)
}

pub fn evidenced_review(version: &str) -> bool {
    [
        CURRENT_DIALOGUE_REVIEW_VERSION,
        FOCUSED_DIALOGUE_REVIEW_VERSION,
        PERSPECTIVE_REVIEW_VERSION,
        EVIDENCE_REVIEW_VERSION,
        GROUNDED_REVIEW_VERSION,
        CAMPAIGN_REVIEW_VERSION,
        CONVERSATION_REVIEW_VERSION,
    ]
    .contains(&version)
}

pub fn reviewed_generation(version: &str) -> bool {
    [
        REVIEWED_DIALOGUE_VERSION,
        CURRENT_REVIEWED_DIALOGUE_VERSION,
        FOCUSED_REVIEWED_DIALOGUE_VERSION,
        PERSPECTIVE_DIALOGUE_VERSION,
        EVIDENCE_DIALOGUE_VERSION,
        GROUNDED_DIALOGUE_VERSION,
        CAMPAIGN_DIALOGUE_VERSION,
        CONVERSATION_DIALOGUE_VERSION,
    ]
    .contains(&version)
}
pub fn semantic_review(version: &str) -> bool {
    version == DIALOGUE_REVIEW_VERSION || evidenced_review(version)
}

pub fn prompt_matches_job(version: &str, profile: RivalProfile, kind: JobKind) -> bool {
    if version == TRAINING_TACTIC_VERSION {
        return kind == JobKind::Tactic && profile == RivalProfile::CounterplayV1;
    }
    if spatial_tactic_version(version) {
        return kind == JobKind::Tactic && profile == RivalProfile::CounterplayV1;
    }
    if version == GUIDED_DIALOGUE_VERSION || reviewed_generation(version) {
        return kind == JobKind::Dialogue;
    }
    if semantic_review(version) {
        return kind == JobKind::DialogueReview;
    }
    prompt_matches_profile(version, profile)
}

pub fn prompt_matches_profile(version: &str, profile: RivalProfile) -> bool {
    match profile {
        RivalProfile::LegacyV2 => [PROMPT_VERSION, CURRENT_PROMPT_VERSION].contains(&version),
        RivalProfile::CounterplayV1 => [
            COUNTERPLAY_PROMPT_VERSION,
            CURRENT_COUNTERPLAY_PROMPT_VERSION,
        ]
        .contains(&version),
    }
}
pub const TACTIC_LOOKAHEAD_TICKS: u64 = 180;
pub const TACTIC_GRACE_TICKS: u64 = 120;
pub const SCHEDULED_CONTEXT_MAX_AGE_TICKS: u64 = TACTIC_LOOKAHEAD_TICKS + TACTIC_GRACE_TICKS;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobKind {
    Dialogue,
    DialogueReview,
    Tactic,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AiJob {
    pub id: u64,
    pub kind: JobKind,
    pub prompt_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_tick: Option<u64>,
    pub observation: RivalObservation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal: Option<Box<DialogueProposal>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<Box<DialogueRevision>>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReviewVerdict {
    Supported,
    UnsupportedFact,
    UnsupportedRule,
    RoleConfusion,
    LessonMismatch,
    Unclear,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DialogueProposal {
    pub generation_job_id: u64,
    pub observation: String,
    pub lesson: LessonId,
    pub text: String,
    pub revision: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DialogueRevision {
    pub proposal: DialogueProposal,
    pub verdict: ReviewVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessment: Option<String>,
}

impl AiJob {
    pub fn campaign_memory(&self) -> Option<&crate::memory::RivalMemorySummary> {
        self.observation
            .dialogue_context
            .as_ref()?
            .evidence
            .as_ref()?
            .accepted_memory
            .as_deref()
    }

    /// Reserve the remaining bounded generation/review chain before any provider work.
    pub fn followup_slots(&self) -> u32 {
        if reviewed_generation(&self.prompt_version) {
            if self.revision.is_some() { 1 } else { 3 }
        } else if semantic_review(&self.prompt_version)
            && self.proposal.as_ref().is_some_and(|p| p.revision == 0)
        {
            2
        } else {
            0
        }
    }

    pub fn valid_review_proposal(&self) -> bool {
        self.kind == JobKind::DialogueReview
            && semantic_review(&self.prompt_version)
            && self.revision.is_none()
            && self.proposal.as_ref().is_some_and(|proposal| {
                proposal.generation_job_id > 0
                    && proposal.revision <= 1
                    && self.valid_dialogue(&proposal.observation, proposal.lesson, &proposal.text)
            })
    }

    fn valid_dialogue(&self, observation: &str, lesson: LessonId, text: &str) -> bool {
        !text.trim().is_empty()
            && text.chars().count() <= 240
            && !text.chars().any(char::is_control)
            && self
                .observation
                .dialogue_context
                .as_ref()
                .filter(|context| {
                    if [CONVERSATION_DIALOGUE_VERSION, CONVERSATION_REVIEW_VERSION]
                        .contains(&self.prompt_version.as_str())
                    {
                        context.catalog_version == crate::conversation::CONVERSATION_CATALOG_VERSION
                            && context.evidence.as_ref().is_some_and(|e| {
                                e.diameter_brace_rule.is_some()
                                    && e.accepted_memory.is_some()
                                    && e.conversation.is_some()
                            })
                    } else if [CAMPAIGN_DIALOGUE_VERSION, CAMPAIGN_REVIEW_VERSION]
                        .contains(&self.prompt_version.as_str())
                    {
                        context.catalog_version == crate::dialogue::CAMPAIGN_CATALOG_VERSION
                            && context.evidence.as_ref().is_some_and(|e| {
                                e.diameter_brace_rule.is_some() && e.accepted_memory.is_some()
                            })
                    } else if [GROUNDED_DIALOGUE_VERSION, GROUNDED_REVIEW_VERSION]
                        .contains(&self.prompt_version.as_str())
                    {
                        context.catalog_version == crate::dialogue::GROUNDED_CATALOG_VERSION
                            && context
                                .evidence
                                .as_ref()
                                .is_some_and(|e| e.diameter_brace_rule.is_some())
                    } else if [EVIDENCE_DIALOGUE_VERSION, EVIDENCE_REVIEW_VERSION]
                        .contains(&self.prompt_version.as_str())
                    {
                        context.catalog_version == crate::dialogue::EVIDENCE_CATALOG_VERSION
                            && context.evidence.is_some()
                    } else if self.prompt_version == GUIDED_DIALOGUE_VERSION {
                        [
                            crate::dialogue::LESSON_CATALOG_VERSION,
                            crate::dialogue::BINDING_LESSON_CATALOG_VERSION,
                        ]
                        .contains(&context.catalog_version.as_str())
                    } else {
                        [
                            crate::dialogue::REVIEWED_LESSON_CATALOG_VERSION,
                            crate::dialogue::BINDING_REVIEW_CATALOG_VERSION,
                        ]
                        .contains(&context.catalog_version.as_str())
                    }
                })
                .and_then(|context| context.source(observation, lesson))
                .is_some()
    }
}

impl State {
    pub fn ai_slots_used(&self) -> u32 {
        self.pending_ai
            .iter()
            .fold(self.ai_jobs_requested, |used, job| {
                used.saturating_add(job.followup_slots())
            })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ModelOutput {
    Dialogue {
        text: String,
    },
    GuidedDialogue {
        observation: String,
        lesson: LessonId,
        text: String,
    },
    DialogueDraft {
        observation: String,
        lesson: LessonId,
        text: String,
    },
    DialogueReview {
        verdict: ReviewVerdict,
    },
    DialogueAssessment {
        verdict: ReviewVerdict,
        claim: String,
        assessment: String,
    },
    Tactic {
        tactic: Tactic,
    },
}

impl ModelOutput {
    pub fn review_verdict(&self) -> Option<ReviewVerdict> {
        match self {
            Self::DialogueReview { verdict } | Self::DialogueAssessment { verdict, .. } => {
                Some(*verdict)
            }
            _ => None,
        }
    }
}

pub const ATOMIC_REVIEW_POLICY: &str = "atomic-review-v1";

/// Independent probabilities of supported facts/rules, clear roles and lesson alignment.
/// This experimental policy requires every positive judgment >= .9; <= .1 rejects.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReviewJudgments {
    pub policy: String,
    pub facts: f64,
    pub rules: f64,
    pub roles: f64,
    pub lesson: f64,
}
impl ReviewJudgments {
    pub fn verdict(&self) -> Option<ReviewVerdict> {
        let values = [
            (self.facts, ReviewVerdict::UnsupportedFact),
            (self.rules, ReviewVerdict::UnsupportedRule),
            (self.roles, ReviewVerdict::RoleConfusion),
            (self.lesson, ReviewVerdict::LessonMismatch),
        ];
        if self.policy != ATOMIC_REVIEW_POLICY
            || values
                .iter()
                .any(|(p, _)| !p.is_finite() || !(0.0..=1.0).contains(p))
        {
            return None;
        }
        if values.iter().all(|(p, _)| *p >= 0.9) {
            return Some(ReviewVerdict::Supported);
        }
        let (lowest, verdict) = values
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("four judgments");
        Some(if lowest <= 0.1 {
            verdict
        } else {
            ReviewVerdict::Unclear
        })
    }
    pub fn assessment(&self) -> String {
        format!(
            "atomic-review-v1: facts={:.3}, rules={:.3}, roles={:.3}, lesson={:.3}; all>=0.9 approve, any<=0.1 reject.",
            self.facts, self.rules, self.roles, self.lesson
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModelResult {
    pub job_id: u64,
    pub context_revision: u64,
    pub prompt_version: String,
    pub model: String,
    /// Configured logical service identity, never an endpoint or credential.
    /// Absent on legacy results; absence must not be filled by guessing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub response_hash: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub output: ModelOutput,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_judgments: Option<Box<ReviewJudgments>>,
}

pub fn valid_provider_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl ModelResult {
    pub fn valid_for(&self, job: &AiJob) -> bool {
        self.job_id == job.id
            && (job.prompt_version != TRAINING_TACTIC_VERSION || job.observation.training_turn.is_some())
            && self.context_revision == job.observation.revision
            && self.prompt_version == job.prompt_version
            && !self.model.is_empty()
            && self.model.len() <= 160
            && self.provider_id.as_deref().is_none_or(valid_provider_id)
            && self.response_hash.len() == 64
            && self.response_hash.bytes().all(|b| b.is_ascii_hexdigit())
            && self.review_judgments.as_ref().is_none_or(|scores| {
                job.kind == JobKind::DialogueReview && evidenced_review(&job.prompt_version)
                    && scores.verdict().is_some()
                    && self.output.review_verdict() == scores.verdict()
                    && matches!(&self.output, ModelOutput::DialogueAssessment {claim,assessment,..}
                        if job.proposal.as_ref().is_some_and(|proposal|*claim==proposal.text) && *assessment==scores.assessment())
            })
            && match (&job.kind, &self.output) {
                (JobKind::Dialogue, ModelOutput::Dialogue { text }) => {
                    job.prompt_version != GUIDED_DIALOGUE_VERSION
                        && !reviewed_generation(&job.prompt_version)
                        && !text.trim().is_empty()
                        && text.chars().count() <= 600
                        && !text.chars().any(|c| c.is_control() && c != '\n')
                }
                (
                    JobKind::Dialogue,
                    ModelOutput::GuidedDialogue {
                        observation,
                        lesson,
                        text,
                    },
                ) => {
                    job.prompt_version == GUIDED_DIALOGUE_VERSION
                        && job.valid_dialogue(observation, *lesson, text)
                }
                (
                    JobKind::Dialogue,
                    ModelOutput::DialogueDraft {
                        observation,
                        lesson,
                        text,
                    },
                ) => {
                    reviewed_generation(&job.prompt_version)
                        && job.proposal.is_none()
                        && job.revision.as_ref().is_none_or(|revision| {
                            revision.proposal.revision == 0
                                && revision.verdict != ReviewVerdict::Supported
                        })
                        && job.valid_dialogue(observation, *lesson, text)
                }
                (JobKind::DialogueReview, ModelOutput::DialogueReview { .. }) => {
                    job.prompt_version == DIALOGUE_REVIEW_VERSION
                        && job.valid_review_proposal()
                }
                (
                    JobKind::DialogueReview,
                    ModelOutput::DialogueAssessment {
                        verdict,
                        claim,
                        assessment,
                    },
                ) => {
                    evidenced_review(&job.prompt_version)
                        && job.valid_review_proposal()
                        && !assessment.trim().is_empty()
                        && assessment.chars().count() <= 160
                        && !assessment.chars().any(char::is_control)
                        && !claim.is_empty()
                        && claim.chars().count() <= 240
                        && job.proposal.as_ref().is_some_and(|proposal| {
                            proposal.revision <= 1
                                && proposal.generation_job_id > 0
                                && proposal.text.contains(claim)
                                && (*verdict != ReviewVerdict::Supported || *claim == proposal.text)
                                && job.valid_dialogue(
                                    &proposal.observation,
                                    proposal.lesson,
                                    &proposal.text,
                                )
                        })
                }
                (JobKind::Tactic, ModelOutput::Tactic { tactic }) => {
                    job.observation.legal_tactics.contains(tactic)
                }
                _ => false,
            }
    }
}

/// Pure scheduling policy. Callers poll recorded results before requesting the next command.
/// No provider/clock I/O: the authority's logical tick determines all deadlines.
pub fn next_rival_command(state: &State, models: bool) -> Option<(Actor, Command)> {
    if state.phase != Phase::Dueling || state.paused || state.rival.chalk < 600 {
        return None;
    }
    if let Some(job) = state.pending_ai.iter().find(|j| j.kind == JobKind::Tactic) {
        let deadline = job
            .scheduled_tick
            .unwrap_or(job.observation.tick)
            .saturating_add(TACTIC_GRACE_TICKS);
        if !models
            || job
                .scheduled_tick
                .is_some_and(|tick| tick != state.next_rival_tick)
            || state.tick >= deadline
        {
            return Some((Actor::System, Command::ExpireAi { job_id: job.id }));
        }
        return None;
    }
    if models
        && state.ai_failed_turn != Some(state.next_rival_tick)
        && state.ai_slots_used() < 16
        && state.tick.saturating_add(TACTIC_LOOKAHEAD_TICKS) >= state.next_rival_tick
        && state.tick < state.next_rival_tick.saturating_add(TACTIC_GRACE_TICKS)
    {
        return Some((
            Actor::System,
            Command::QueueTactic {
                due_tick: state.next_rival_tick,
                prompt_version: state.rival_profile.prompt_version().into(),
            },
        ));
    }
    if state.tick < state.next_rival_tick {
        return None;
    }
    let observed = state.rival_observation();
    let tactic = if observed.visible_braces > 0 || observed.memory.braced_encounters > 0 {
        Tactic::PressureBrace
    } else {
        Tactic::ProbeWeakArc
    };
    Some((Actor::Rival, Command::RivalPlan { tactic }))
}
