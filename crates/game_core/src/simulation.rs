use crate::ai::*;
use crate::binding::{BindingError, BindingLayout, BindingLink, BindingPattern};
use crate::chalk::TrainingLoadout;
use crate::chalkling::*;
use crate::dialogue::{DialogueContext, DialogueSource};
use crate::stroke::{MAX_STROKE_POINTS, PendingStroke, StrokeEnd};
use crate::wave::{WaveKind, WaveStroke};
use crate::{RULESET, SCHEMA_VERSION, Vec2, geometry::*};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const INITIAL_CHALK: u32 = 20_000;
pub const PLAYER_CENTER: Vec2 = Vec2::new(0.0, -0.75);
pub const RIVAL_CENTER: Vec2 = Vec2::new(0.0, 0.75);

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Actor {
    Player,
    Rival,
    System,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Phase {
    Preparing,
    Dueling,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tool {
    Circle,
    CircleSimpleV1,
    Brace,
    Repair,
    RoundWave,
    SawWave,
    Chalkling,
    Erase,
    BindingTetherV1,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tactic {
    ProbeWeakArc,
    PressureBrace,
    SendChalkling,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Technique {
    DiameterBracing,
}

/// Evidence from an accepted EncounterEnded, never a model's reward proposal.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BreachLesson {
    pub encounter: u32,
    pub player_won: bool,
    pub breached_arc: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Apprenticeship {
    pub diameter_bracing: Option<BreachLesson>,
    pub available_breach: Option<BreachLesson>,
}

/// Encounter-pinned gameplay adaptations, independent of provider prompt versions.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum RivalProfile {
    #[default]
    LegacyV2,
    CounterplayV1,
}

impl RivalProfile {
    pub fn is_legacy(&self) -> bool {
        *self == Self::LegacyV2
    }

    pub fn prompt_version(self) -> &'static str {
        match self {
            Self::LegacyV2 => CURRENT_PROMPT_VERSION,
            Self::CounterplayV1 => CURRENT_COUNTERPLAY_PROMPT_VERSION,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Command {
    TrainingV1(crate::training::TrainingCommand),
    Draw {
        tool: Tool,
        points: Vec<Vec2>,
    },
    StrokeChunk {
        stroke_id: u64,
        tool: Tool,
        index: u32,
        points: Vec<Vec2>,
        finish: bool,
    },
    CancelStroke {
        stroke_id: u64,
    },
    StartDuel,
    StartTrainingDuel,
    BeginApprenticeship,
    StudyBreach {
        encounter: u32,
    },
    Advance {
        ticks: u32,
    },
    SetPaused {
        paused: bool,
    },
    SelectTrainingLoadout {
        loadout: TrainingLoadout,
    },
    SelectBindingPatternV1 {
        pattern: Option<BindingPattern>,
    },
    Refill,
    Rematch,
    RivalPlan {
        tactic: Tactic,
    },
    QueueAi {
        kind: JobKind,
    },
    QueueRivalConversationV1 {
        memory: Box<crate::memory::RivalMemorySummary>,
    },
    QueueCampaignDialogue {
        memory: Box<crate::memory::RivalMemorySummary>,
    },
    QueueAiVersioned {
        kind: JobKind,
        prompt_version: String,
    },
    QueueTactic {
        due_tick: u64,
        prompt_version: String,
    },
    CompleteAi {
        result: ModelResult,
    },
    ExpireAi {
        job_id: u64,
    },
    OrderScouts {
        order: ScoutOrder,
    },
    Concede,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Request {
    pub id: u64,
    pub expected_revision: u64,
    pub actor: Actor,
    pub command: Command,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Fighter {
    pub chalk: u32,
    pub vitality: u32,
    pub defense: Option<Defense>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Projectile {
    pub id: u64,
    pub owner: Actor,
    pub tool: Tool,
    pub from: Vec2,
    pub to: Vec2,
    pub launched_tick: u64,
    pub impact_tick: u64,
    pub target_arc: usize,
    pub damage: f32,
}

impl Projectile {
    pub fn position_at(&self, tick: u64) -> Vec2 {
        let duration = (self.impact_tick - self.launched_tick).max(1) as f32;
        self.from.lerp(
            self.to,
            (tick.saturating_sub(self.launched_tick) as f32 / duration).clamp(0.0, 1.0),
        )
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RivalMemory {
    pub encounters: u32,
    pub player_wins: u32,
    pub braced_encounters: u32,
    pub last_breached_arc: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct State {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training: Option<crate::training::Training>,
    pub schema_version: u32,
    pub ruleset: String,
    pub revision: u64,
    pub tick: u64,
    pub encounter: u32,
    pub phase: Phase,
    pub paused: bool,
    pub player: Fighter,
    pub rival: Fighter,
    pub projectiles: Vec<Projectile>,
    pub chalklings: Vec<Chalkling>,
    pub next_chalkling_id: u64,
    #[serde(default)]
    pub pending_stroke: Option<PendingStroke>,
    #[serde(default)]
    pub last_streamed_stroke_id: u64,
    pub last_stroke: Vec<Vec2>,
    pub last_tool: Tool,
    pub message: String,
    pub memory: RivalMemory,
    pub braces: u32,
    pub next_rival_tick: u64,
    pub next_projectile_id: u64,
    pub pending_ai: Vec<AiJob>,
    #[serde(default)]
    pub ai_failed_turn: Option<u64>,
    pub ai_jobs_requested: u32,
    pub dialogue: String,
    #[serde(default, skip_serializing_if = "RivalProfile::is_legacy")]
    pub rival_profile: RivalProfile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_model_tactic: Option<Tactic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apprenticeship: Option<Apprenticeship>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialogue_source: Option<DialogueSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training_loadout: Option<TrainingLoadout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_pattern: Option<BindingPattern>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            training: None,
            schema_version: SCHEMA_VERSION,
            ruleset: RULESET.into(),
            revision: 0,
            tick: 0,
            encounter: 1,
            phase: Phase::Preparing,
            paused: false,
            player: Fighter {
                chalk: INITIAL_CHALK,
                vitality: 100,
                defense: None,
            },
            rival: Fighter {
                chalk: INITIAL_CHALK,
                vitality: 100,
                defense: Some(
                    Defense::analyze(&circle_fixture(RIVAL_CENTER, 0.32, 0.13))
                        .expect("valid built-in defense"),
                ),
            },
            projectiles: Vec::new(),
            chalklings: Vec::new(),
            next_chalkling_id: 1,
            pending_stroke: None,
            last_streamed_stroke_id: 0,
            last_stroke: Vec::new(),
            last_tool: Tool::Circle,
            message: "Draw a closed circle around the near marker. Then begin the duel.".into(),
            memory: RivalMemory::default(),
            braces: 0,
            next_rival_tick: 180,
            next_projectile_id: 1,
            pending_ai: Vec::new(),
            ai_failed_turn: None,
            ai_jobs_requested: 0,
            dialogue: "Model dialogue appears here when a separate worker is enabled.".into(),
            rival_profile: RivalProfile::LegacyV2,
            last_model_tactic: None,
            apprenticeship: None,
            dialogue_source: None,
            training_loadout: None,
            binding_pattern: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Event {
    TrainingChangedV1 {
        training: crate::training::Training,
    },
    TrainingBoardResetV1 {
        next_encounter: bool,
    },
    StrokeChunkAccepted {
        stroke_id: u64,
        tool: Tool,
        index: u32,
        points: Vec<Vec2>,
        length_nm: u64,
        charged: u32,
    },
    StrokeClosed {
        stroke_id: u64,
        reason: StrokeEnd,
    },
    ChalkSpent {
        actor: Actor,
        amount: u32,
    },
    StrokeAccepted {
        tool: Tool,
        points: Vec<Vec2>,
    },
    DefenseSet {
        actor: Actor,
        defense: Option<Defense>,
    },
    BraceAdded,
    BindingPatternSelectedV1 {
        pattern: Option<BindingPattern>,
    },
    BindingJunctionWeakenedV1 {
        arc: usize,
    },
    Message {
        text: String,
    },
    DuelStarted,
    ApprenticeshipStarted,
    TechniqueLearned {
        technique: Technique,
        source: BreachLesson,
    },
    RivalProfilePinned {
        profile: RivalProfile,
    },
    TickAdvanced {
        tick: u64,
    },
    Paused {
        paused: bool,
    },
    ProjectileLaunched {
        projectile: Projectile,
    },
    ProjectileResolved {
        id: u64,
    },
    ArcDamaged {
        actor: Actor,
        arc: usize,
        damage: f32,
    },
    ArcRepaired {
        arc: usize,
        material: f32,
    },
    RivalScheduled {
        tick: u64,
    },
    EncounterEnded {
        player_won: bool,
        breached_arc: usize,
    },
    TrainingLoadoutSelected {
        loadout: TrainingLoadout,
    },
    ChalkRefilled,
    Rematched,
    AiRequested {
        job: Box<AiJob>,
    },
    AiCompleted {
        result: ModelResult,
    },
    AiExpired {
        job_id: u64,
    },
    ScoutCreated {
        scout: Chalkling,
    },
    ScoutOrdered {
        id: u64,
        mode: ScoutMode,
    },
    ScoutWounded {
        id: u64,
        damage: f32,
    },
    ScoutDestroyed {
        id: u64,
    },
    ScoutAttackScheduled {
        id: u64,
        tick: u64,
    },
    EncounterConceded,
}

#[derive(Debug, Error)]
pub enum CommandError {
    #[error("State changed; retry against its current revision.")]
    Stale,
    #[error("Actor cannot issue this command.")]
    Unauthorized,
    #[error("Action is not available in this phase.")]
    WrongPhase,
    #[error("Invalid stroke or action: {0}")]
    Invalid(String),
    #[error("Out of chalk. Return to training preparation to refill.")]
    NoChalk,
    #[error("Study a completed breach to unlock diameter bracing.")]
    TechniqueLocked,
}

pub(crate) struct Transaction {
    pub(crate) state: State,
    pub(crate) events: Vec<Event>,
}
impl Transaction {
    pub(crate) fn emit(&mut self, event: Event) {
        if matches!(
            event,
            Event::EncounterEnded { .. }
                | Event::EncounterConceded
                | Event::Paused { paused: true }
        ) && let Some(stroke) = &self.state.pending_stroke
        {
            let closed = Event::StrokeClosed {
                stroke_id: stroke.id,
                reason: StrokeEnd::Interrupted,
            };
            self.state.apply(&closed);
            self.events.push(closed);
        }
        self.state.apply(&event);
        self.events.push(event);
    }
    pub(crate) fn message(&mut self, text: impl Into<String>) {
        self.emit(Event::Message { text: text.into() });
    }
}

impl Command {
    pub fn proposed_campaign_memory(&self) -> Option<&crate::memory::RivalMemorySummary> {
        match self {
            Self::QueueCampaignDialogue { memory } | Self::QueueRivalConversationV1 { memory } => {
                Some(memory)
            }
            _ => None,
        }
    }
}

impl State {
    /// Current-state/bounds check only; the authority must verify complete historical evidence.
    pub fn campaign_memory_consistent(
        &self,
        m: &crate::memory::RivalMemorySummary,
        at_request: bool,
    ) -> bool {
        use crate::{dialogue::BracingAccess, memory::*};
        let access = match &self.apprenticeship {
            None => BracingAccess::UnrestrictedLegacy,
            Some(p) => p
                .diameter_bracing
                .clone()
                .map_or(BracingAccess::Locked, BracingAccess::Learned),
        };
        m.version == MEMORY_VERSION && m.owner == Actor::Player
            && m.current_encounter == self.encounter && m.completed_encounters == self.memory.encounters && m.player_wins == self.memory.player_wins
            && u64::from(m.player_wins)+u64::from(m.player_breached_losses)+u64::from(m.player_concessions) == u64::from(m.completed_encounters)
            && m.diameter_bracing == access && m.recent_outcomes.len() <= RECENT_OUTCOMES
            && (if at_request {m.history_event_count == self.revision} else {m.history_event_count <= self.revision})
            && m.recent_outcomes.iter().all(|e|e.event_sequence < m.history_event_count)
            && m.last_breach.as_ref().is_none_or(|e|e.event_sequence < m.history_event_count)
            && m.learning_event.as_ref().is_none_or(|e|e.event_sequence < m.history_event_count && e.value.learner == Actor::Player && matches!(&access, BracingAccess::Learned(source) if source == &e.value.source))
    }

    fn dialogue_context_for_job(
        &self,
        job: &AiJob,
    ) -> Result<crate::dialogue::DialogueContext, CommandError> {
        let mut context = self.dialogue_context_for(&job.prompt_version);
        if [
            CAMPAIGN_DIALOGUE_VERSION,
            CAMPAIGN_REVIEW_VERSION,
            CONVERSATION_DIALOGUE_VERSION,
            CONVERSATION_REVIEW_VERSION,
        ]
        .contains(&job.prompt_version.as_str())
        {
            let memory = job.campaign_memory().ok_or(CommandError::Stale)?;
            if !self.campaign_memory_consistent(memory, false) {
                return Err(CommandError::Stale);
            }
            if [CONVERSATION_DIALOGUE_VERSION, CONVERSATION_REVIEW_VERSION]
                .contains(&job.prompt_version.as_str())
            {
                return self.conversation_context(memory);
            }
            context
                .evidence
                .as_mut()
                .expect("campaign evidence")
                .accepted_memory = Some(Box::new(memory.clone()));
        }
        Ok(context)
    }

    pub fn decide(&self, request: &Request) -> Result<Vec<Event>, CommandError> {
        if self.training.is_some() || matches!(request.command, Command::TrainingV1(_)) {
            return crate::training::decide(self, request);
        }
        self.decide_legacy(request)
    }

    pub(crate) fn decide_legacy(&self, request: &Request) -> Result<Vec<Event>, CommandError> {
        if request.expected_revision != self.revision {
            return Err(CommandError::Stale);
        }
        let authorized = matches!(
            (&request.actor, &request.command),
            (
                Actor::Player,
                Command::Draw { .. }
                    | Command::StrokeChunk { .. }
                    | Command::CancelStroke { .. }
                    | Command::StartDuel
                    | Command::StartTrainingDuel
                    | Command::BeginApprenticeship
                    | Command::StudyBreach { .. }
                    | Command::SelectTrainingLoadout { .. }
                    | Command::SelectBindingPatternV1 { .. }
                    | Command::Refill
                    | Command::Rematch
                    | Command::OrderScouts { .. }
                    | Command::Concede
            ) | (
                Actor::System,
                Command::Advance { .. }
                    | Command::SetPaused { .. }
                    | Command::QueueAi { .. }
                    | Command::QueueAiVersioned { .. }
                    | Command::QueueCampaignDialogue { .. }
                    | Command::QueueRivalConversationV1 { .. }
                    | Command::QueueTactic { .. }
                    | Command::CompleteAi { .. }
                    | Command::ExpireAi { .. }
            ) | (Actor::Rival, Command::RivalPlan { .. })
        );
        if !authorized {
            return Err(CommandError::Unauthorized);
        }
        if let Command::Draw { tool, .. } | Command::StrokeChunk { tool, .. } = &request.command
            && !self.can_use_tool(*tool)
        {
            return Err(if *tool == Tool::Brace && self.binding_pattern.is_none() {
                CommandError::TechniqueLocked
            } else {
                CommandError::Invalid(
                    "This tool is unavailable under the selected circle rules.".into(),
                )
            });
        }
        if self.pending_stroke.is_some()
            && matches!(
                request.command,
                Command::Draw { .. }
                    | Command::StartDuel
                    | Command::StartTrainingDuel
                    | Command::BeginApprenticeship
                    | Command::StudyBreach { .. }
                    | Command::SelectTrainingLoadout { .. }
                    | Command::Refill
                    | Command::Rematch
            )
        {
            return Err(CommandError::Invalid(
                "finish or cancel the active stroke first".into(),
            ));
        }
        let mut tx = Transaction {
            state: self.clone(),
            events: Vec::new(),
        };
        match &request.command {
            Command::TrainingV1(_) => return Err(CommandError::WrongPhase),
            Command::BeginApprenticeship => {
                if self.phase != Phase::Preparing {
                    return Err(CommandError::WrongPhase);
                }
                if self.apprenticeship.is_none() {
                    if self.player.defense.is_some() || !self.chalklings.is_empty() {
                        return Err(CommandError::Invalid(
                            "rematch into empty preparation before enrolling".into(),
                        ));
                    }
                    tx.emit(Event::ApprenticeshipStarted);
                    tx.message("Apprenticeship: draw a circle and finish a breach duel. Study its outcome to learn diameter bracing. Winning is not required; conceding does not earn this lesson.");
                }
            }
            Command::StudyBreach { encounter } => {
                if self.phase == Phase::Dueling {
                    return Err(CommandError::WrongPhase);
                }
                let apprenticeship = self
                    .apprenticeship
                    .as_ref()
                    .ok_or_else(|| CommandError::Invalid("begin an apprenticeship first".into()))?;
                if let Some(learned) = &apprenticeship.diameter_bracing {
                    if learned.encounter != *encounter {
                        return Err(CommandError::Invalid(
                            "diameter bracing is already learned".into(),
                        ));
                    }
                } else {
                    let source = apprenticeship
                        .available_breach
                        .as_ref()
                        .filter(|source| source.encounter == *encounter)
                        .ok_or_else(|| {
                            CommandError::Invalid("no accepted breach for that lesson".into())
                        })?;
                    tx.emit(Event::TechniqueLearned {
                        technique: Technique::DiameterBracing,
                        source: source.clone(),
                    });
                    if self.binding_pattern.is_some() {
                        tx.message(format!("Diameter-brace training learned from duel {}. Select that separate training profile in empty preparation to use it; binding circles do not gain physical guide reinforcement.",source.encounter));
                    } else {
                        tx.message(format!("Diameter bracing learned from duel {}'s breach at arc {}. In your next defense, draw a straight diameter through the center to support its endpoint arcs. Drawing still costs chalk.", source.encounter, source.breached_arc));
                    }
                }
            }
            Command::Concede => {
                if self.phase != Phase::Dueling {
                    return Err(CommandError::WrongPhase);
                }
                tx.emit(Event::EncounterConceded);
                tx.message("You conceded the training duel. Refill chalk and rematch when ready.");
            }
            Command::OrderScouts { order } => {
                if !matches!(self.phase, Phase::Preparing | Phase::Dueling) || self.paused {
                    return Err(CommandError::WrongPhase);
                }
                let scouts: Vec<_> = self
                    .chalklings
                    .iter()
                    .filter(|c| c.owner == Actor::Player)
                    .cloned()
                    .collect();
                if scouts.is_empty() {
                    return Err(CommandError::Invalid("draw a scout first".into()));
                }
                for scout in scouts {
                    let position = scout.position_at(self.tick);
                    let mode = match order {
                        ScoutOrder::Hold => ScoutMode::Held { position },
                        ScoutOrder::Attack => {
                            let target = self
                                .rival
                                .defense
                                .as_ref()
                                .ok_or(CommandError::WrongPhase)?;
                            let arc = visible_weak_arc(target, position, false);
                            Chalkling::attack_mode(
                                position,
                                target.point_on_arc(arc),
                                arc,
                                self.tick,
                            )
                        }
                    };
                    tx.emit(Event::ScoutOrdered { id: scout.id, mode });
                }
                tx.message(match order {
                    ScoutOrder::Attack => "Scouts released to attack Sera's circle.",
                    ScoutOrder::Hold => {
                        "Scouts hold position. Their bodies can intercept approaching attacks."
                    }
                });
            }
            Command::QueueCampaignDialogue { memory }
            | Command::QueueRivalConversationV1 { memory } => {
                if !self.campaign_memory_consistent(memory, true) {
                    return Err(CommandError::Stale);
                }
                tx.queue_ai(
                    JobKind::Dialogue,
                    if matches!(request.command, Command::QueueRivalConversationV1 { .. }) {
                        CONVERSATION_DIALOGUE_VERSION
                    } else {
                        CAMPAIGN_DIALOGUE_VERSION
                    },
                    None,
                    Some(memory),
                )?;
            }
            Command::QueueAi { kind } | Command::QueueAiVersioned { kind, .. } => {
                let prompt_version = match &request.command {
                    Command::QueueAiVersioned { prompt_version, .. } => prompt_version.as_str(),
                    _ => PROMPT_VERSION,
                };
                tx.queue_ai(*kind, prompt_version, None, None)?;
            }
            Command::QueueTactic {
                due_tick,
                prompt_version,
            } => {
                tx.queue_ai(JobKind::Tactic, prompt_version, Some(*due_tick), None)?;
            }
            Command::CompleteAi { result } => {
                let job = self
                    .pending_ai
                    .iter()
                    .find(|j| j.id == result.job_id)
                    .ok_or_else(|| CommandError::Invalid("unknown/completed AI job".into()))?;
                if !result.valid_for(job)
                    || job.observation.encounter != self.encounter
                    || job.observation.rival_profile != self.rival_profile
                {
                    return Err(CommandError::Invalid("invalid AI result or context".into()));
                }
                if matches!(job.kind, JobKind::Dialogue | JobKind::DialogueReview)
                    && job.observation.memory != self.memory
                {
                    return Err(CommandError::Stale);
                }
                if (job.prompt_version == GUIDED_DIALOGUE_VERSION
                    || reviewed_generation(&job.prompt_version)
                    || semantic_review(&job.prompt_version))
                    && job.observation.dialogue_context.as_ref()
                        != Some(&self.dialogue_context_for_job(job)?)
                {
                    return Err(CommandError::Stale);
                }
                if job.kind == JobKind::Tactic {
                    if self.phase != Phase::Dueling
                        || self.paused
                        || self.tick < self.next_rival_tick
                        || job
                            .scheduled_tick
                            .is_some_and(|tick| tick != self.next_rival_tick)
                        || job
                            .scheduled_tick
                            .is_some_and(|due| self.tick > due.saturating_add(TACTIC_GRACE_TICKS))
                        || self.tick.saturating_sub(job.observation.tick)
                            > if job.scheduled_tick.is_some() {
                                SCHEDULED_CONTEXT_MAX_AGE_TICKS
                            } else {
                                180
                            }
                        || self.rival_observation().player_weak_arc
                            != job.observation.player_weak_arc
                        || self.braces != job.observation.visible_braces
                        || self.rival_observation().visible_player_scouts
                            != job.observation.visible_player_scouts
                    {
                        return Err(CommandError::Stale);
                    }
                    if let ModelOutput::Tactic { tactic } = result.output {
                        tx.rival_attack(tactic)?;
                    }
                }
                tx.emit(Event::AiCompleted {
                    result: result.clone(),
                });
                if let ModelOutput::DialogueDraft {
                    observation,
                    lesson,
                    text,
                } = &result.output
                {
                    let proposal = DialogueProposal {
                        generation_job_id: job.id,
                        observation: observation.clone(),
                        lesson: *lesson,
                        text: text.clone(),
                        revision: u8::from(job.revision.is_some()),
                    };
                    tx.queue_dialogue_followup(
                        JobKind::DialogueReview,
                        if job.prompt_version == CONVERSATION_DIALOGUE_VERSION {
                            CONVERSATION_REVIEW_VERSION
                        } else if job.prompt_version == CAMPAIGN_DIALOGUE_VERSION {
                            CAMPAIGN_REVIEW_VERSION
                        } else if job.prompt_version == GROUNDED_DIALOGUE_VERSION {
                            GROUNDED_REVIEW_VERSION
                        } else if job.prompt_version == EVIDENCE_DIALOGUE_VERSION {
                            EVIDENCE_REVIEW_VERSION
                        } else if job.prompt_version == PERSPECTIVE_DIALOGUE_VERSION {
                            PERSPECTIVE_REVIEW_VERSION
                        } else if job.prompt_version == FOCUSED_REVIEWED_DIALOGUE_VERSION {
                            FOCUSED_DIALOGUE_REVIEW_VERSION
                        } else if job.prompt_version == CURRENT_REVIEWED_DIALOGUE_VERSION {
                            CURRENT_DIALOGUE_REVIEW_VERSION
                        } else {
                            DIALOGUE_REVIEW_VERSION
                        },
                        Some(proposal),
                        None,
                        job.campaign_memory(),
                    )?;
                } else if let Some(verdict) = result.output.review_verdict()
                    && verdict != ReviewVerdict::Supported
                    && let Some(proposal) = job.proposal.as_deref()
                    && proposal.revision == 0
                {
                    tx.queue_dialogue_followup(
                        JobKind::Dialogue,
                        if job.prompt_version == CONVERSATION_REVIEW_VERSION {
                            CONVERSATION_DIALOGUE_VERSION
                        } else if job.prompt_version == CAMPAIGN_REVIEW_VERSION {
                            CAMPAIGN_DIALOGUE_VERSION
                        } else if job.prompt_version == GROUNDED_REVIEW_VERSION {
                            GROUNDED_DIALOGUE_VERSION
                        } else if job.prompt_version == EVIDENCE_REVIEW_VERSION {
                            EVIDENCE_DIALOGUE_VERSION
                        } else if job.prompt_version == PERSPECTIVE_REVIEW_VERSION {
                            PERSPECTIVE_DIALOGUE_VERSION
                        } else if job.prompt_version == FOCUSED_DIALOGUE_REVIEW_VERSION {
                            FOCUSED_REVIEWED_DIALOGUE_VERSION
                        } else if job.prompt_version == CURRENT_DIALOGUE_REVIEW_VERSION {
                            CURRENT_REVIEWED_DIALOGUE_VERSION
                        } else {
                            REVIEWED_DIALOGUE_VERSION
                        },
                        None,
                        Some(DialogueRevision {
                            proposal: proposal.clone(),
                            verdict,
                            assessment: match &result.output {
                                ModelOutput::DialogueAssessment {
                                    claim, assessment, ..
                                } => Some(format!("Claim: {claim}; assessment: {assessment}")),
                                _ => None,
                            },
                        }),
                        job.campaign_memory(),
                    )?;
                }
            }
            Command::ExpireAi { job_id } => {
                if !self.pending_ai.iter().any(|j| j.id == *job_id) {
                    return Err(CommandError::Invalid("unknown AI job".into()));
                }
                tx.emit(Event::AiExpired { job_id: *job_id });
            }
            Command::StrokeChunk {
                stroke_id,
                tool,
                index,
                points,
                finish,
            } => {
                tx.stroke_chunk(*stroke_id, *tool, *index, points, *finish)?;
            }
            Command::CancelStroke { stroke_id } => {
                if !self
                    .pending_stroke
                    .as_ref()
                    .is_some_and(|s| s.id == *stroke_id)
                {
                    return Err(CommandError::Invalid("unknown active stroke".into()));
                }
                tx.emit(Event::StrokeClosed {
                    stroke_id: *stroke_id,
                    reason: StrokeEnd::Cancelled,
                });
                tx.message(
                    "Stroke cancelled. Deposited chalk remains spent; no new effect activated.",
                );
            }
            Command::Draw { tool, points } => tx.draw(*tool, points)?,
            Command::StartDuel | Command::StartTrainingDuel => {
                if self.phase != Phase::Preparing || self.player.defense.is_none() {
                    return Err(CommandError::WrongPhase);
                }
                if matches!(request.command, Command::StartTrainingDuel) {
                    tx.emit(Event::RivalProfilePinned {
                        profile: RivalProfile::CounterplayV1,
                    });
                }
                tx.emit(Event::DuelStarted);
                if tx.state.rival_profile == RivalProfile::CounterplayV1 {
                    tx.message("Sera: Probe is a quick round wave; brace pressure is a slower, heavier saw wave. Guards can intercept both. Watch the marked arc.");
                } else {
                    tx.message("Sera: Let us see where your circle holds. Watch the marked arc.");
                }
            }
            Command::Advance { ticks } => {
                if *ticks == 0 || *ticks > 120 {
                    return Err(CommandError::Invalid("tick batch must be 1..120".into()));
                }
                if self.phase != Phase::Dueling || self.paused {
                    return Ok(Vec::new());
                }
                tx.advance(*ticks);
            }
            Command::SetPaused { paused } => tx.emit(Event::Paused { paused: *paused }),
            Command::SelectTrainingLoadout { loadout } => {
                if self.phase != Phase::Preparing {
                    return Err(CommandError::WrongPhase);
                }
                if !self.can_select_loadout() {
                    return Err(CommandError::Invalid(
                        "Choose supplies before drawing, or rematch into empty preparation.".into(),
                    ));
                }
                if self.training_loadout != Some(*loadout) {
                    tx.emit(Event::TrainingLoadoutSelected { loadout: *loadout });
                    tx.message(format!("{}. Refills and rematches restore this supply. Geometry and drawing cost are unchanged.", loadout.label()));
                }
            }
            Command::SelectBindingPatternV1 { pattern } => {
                if !self.can_select_loadout() {
                    return Err(CommandError::Invalid(
                        "Choose circle rules in empty preparation; rematch before changing them."
                            .into(),
                    ));
                }
                if self.binding_pattern != *pattern {
                    tx.emit(Event::BindingPatternSelectedV1 { pattern: *pattern });
                    tx.message(match pattern {
                        Some(p) => format!("{}-point binding circle selected. Draw a circle, scouts and tethers. The first accepted tether sets rotation; guide diameters are not drawn. Off-point junctions halve local capacity.",p.count()),
                        None => "Diameter-brace training adaptation selected.".into(),
                    });
                }
            }
            Command::Refill => {
                if self.phase == Phase::Dueling {
                    return Err(CommandError::WrongPhase);
                }
                tx.emit(Event::ChalkRefilled);
                tx.message("Training chalk refilled. No separate mana is needed.");
            }
            Command::Rematch => {
                if self.phase == Phase::Dueling {
                    return Err(CommandError::WrongPhase);
                }
                tx.emit(Event::Rematched);
                tx.message(format!(
                    "Sera remembers {} completed duel(s). Draw your next defense.",
                    self.memory.encounters
                ));
            }
            Command::RivalPlan { tactic } => {
                if self.phase != Phase::Dueling || self.paused || self.tick < self.next_rival_tick {
                    return Err(CommandError::WrongPhase);
                }
                tx.rival_attack(*tactic)?;
            }
        }
        Ok(tx.events)
    }

    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::TrainingChangedV1 { training } => self.training = Some(training.clone()),
            Event::TrainingBoardResetV1 { next_encounter } => {
                *self = Self {
                    revision: self.revision,
                    encounter: self.encounter + u32::from(*next_encounter),
                    memory: self.memory.clone(),
                    last_streamed_stroke_id: self.last_streamed_stroke_id,
                    last_model_tactic: self.last_model_tactic,
                    apprenticeship: self.apprenticeship.clone(),
                    training_loadout: self.training_loadout,
                    binding_pattern: self.binding_pattern,
                    training: self.training.clone(),
                    ..Self::default()
                };
                self.player.chalk = self.training_chalk_capacity();
            }
            Event::ApprenticeshipStarted => self.apprenticeship = Some(Apprenticeship::default()),
            Event::TechniqueLearned {
                technique: Technique::DiameterBracing,
                source,
            } => {
                if let Some(apprenticeship) = &mut self.apprenticeship {
                    apprenticeship.diameter_bracing = Some(source.clone());
                    apprenticeship.available_breach = None;
                }
            }
            Event::StrokeChunkAccepted {
                stroke_id,
                tool,
                index,
                points,
                length_nm,
                charged,
            } => {
                if self.pending_stroke.is_none() {
                    self.pending_stroke = Some(PendingStroke::new(*stroke_id, *tool));
                    self.last_stroke.clear();
                    self.last_streamed_stroke_id = *stroke_id;
                }
                let stroke = self.pending_stroke.as_mut().expect("chunk opens a stroke");
                stroke.next_chunk = index + 1;
                stroke.points.extend(points);
                stroke.length_nm = *length_nm;
                stroke.charged = *charged;
                self.last_stroke.extend(points);
                self.last_tool = *tool;
            }
            Event::StrokeClosed { .. } => self.pending_stroke = None,
            Event::EncounterConceded => {
                self.phase = Phase::Lost;
                self.memory.encounters += 1;
                self.memory.braced_encounters += u32::from(self.braces > 0);
                self.memory.last_breached_arc = None;
                self.projectiles.clear();
            }
            Event::ScoutCreated { scout } => {
                self.next_chalkling_id = self.next_chalkling_id.max(scout.id + 1);
                self.chalklings.push(scout.clone());
            }
            Event::ScoutOrdered { id, mode } => {
                if let Some(scout) = self.chalklings.iter_mut().find(|c| c.id == *id) {
                    scout.mode = mode.clone();
                }
                if !matches!(mode, ScoutMode::Bound { .. }) {
                    self.remove_binding(*id);
                }
            }
            Event::ScoutWounded { id, damage } => {
                if let Some(scout) = self.chalklings.iter_mut().find(|c| c.id == *id) {
                    scout.health = (scout.health - damage).max(0.0);
                }
            }
            Event::ScoutDestroyed { id } => {
                self.chalklings.retain(|c| c.id != *id);
                self.remove_binding(*id);
            }
            Event::ScoutAttackScheduled { id, tick } => {
                if let Some(scout) = self.chalklings.iter_mut().find(|c| c.id == *id) {
                    scout.next_attack_tick = *tick;
                }
            }
            Event::AiRequested { job } => {
                self.ai_jobs_requested += 1;
                self.pending_ai.push((**job).clone());
                if job.revision.is_some() {
                    self.dialogue = "Sera is revising her lesson.".into();
                    self.dialogue_source = None;
                }
            }
            Event::AiCompleted { result } => {
                let campaign_context = self
                    .pending_ai
                    .iter()
                    .find(|job| {
                        job.id == result.job_id
                            && [
                                CAMPAIGN_DIALOGUE_VERSION,
                                CAMPAIGN_REVIEW_VERSION,
                                CONVERSATION_DIALOGUE_VERSION,
                                CONVERSATION_REVIEW_VERSION,
                            ]
                            .contains(&job.prompt_version.as_str())
                    })
                    .and_then(|job| job.observation.dialogue_context.clone());
                let proposal = self
                    .pending_ai
                    .iter()
                    .find(|job| job.id == result.job_id)
                    .and_then(|job| job.proposal.clone());
                self.pending_ai.retain(|j| j.id != result.job_id);
                if (result.prompt_version == CURRENT_COUNTERPLAY_PROMPT_VERSION
                    || result.prompt_version == crate::training::TACTIC_VERSION
                    || spatial_tactic_version(&result.prompt_version))
                    && let ModelOutput::Tactic { tactic } = result.output
                {
                    self.last_model_tactic = Some(tactic);
                }
                if let ModelOutput::Dialogue { text } = &result.output {
                    self.dialogue = text.clone();
                    self.dialogue_source = None;
                } else if let ModelOutput::GuidedDialogue {
                    observation,
                    lesson,
                    text,
                } = &result.output
                {
                    // Decide checked this exact teaching context before accepting the result.
                    self.dialogue = format!("{observation} {text}");
                    self.dialogue_source = self
                        .dialogue_context_for(&result.prompt_version)
                        .source(observation, *lesson);
                } else if matches!(result.output, ModelOutput::DialogueDraft { .. }) {
                    self.dialogue = "Sera is checking her lesson.".into();
                    self.dialogue_source = None;
                } else if let Some(verdict) = result.output.review_verdict() {
                    self.dialogue_source = None;
                    if verdict == ReviewVerdict::Supported
                        && let Some(proposal) = proposal
                    {
                        self.dialogue = format!("{} {}", proposal.observation, proposal.text);
                        let context = campaign_context
                            .unwrap_or_else(|| self.dialogue_context_for(&result.prompt_version));
                        self.dialogue_source =
                            context.source(&proposal.observation, proposal.lesson);
                    } else {
                        self.dialogue =
                            "Sera could not substantiate that lesson. Training remains playable."
                                .into();
                    }
                }
            }
            Event::AiExpired { job_id } => {
                if let Some(job) = self
                    .pending_ai
                    .iter()
                    .find(|j| j.id == *job_id && j.kind == JobKind::Tactic)
                {
                    self.ai_failed_turn = Some(job.scheduled_tick.unwrap_or(self.next_rival_tick));
                }
                if self.pending_ai.iter().any(|j| {
                    j.id == *job_id && matches!(j.kind, JobKind::Dialogue | JobKind::DialogueReview)
                }) {
                    self.dialogue = "Model dialogue unavailable; training remains playable.".into();
                    self.dialogue_source = None;
                }
                self.pending_ai.retain(|j| j.id != *job_id);
            }
            Event::ChalkSpent { actor, amount } => self.fighter_mut(*actor).chalk -= amount,
            Event::StrokeAccepted { tool, points } => {
                self.last_tool = *tool;
                self.last_stroke = points.clone();
            }
            Event::DefenseSet { actor, defense } => {
                self.fighter_mut(*actor).defense = defense.clone()
            }
            Event::BraceAdded => self.braces += 1,
            Event::BindingPatternSelectedV1 { pattern } => self.binding_pattern = *pattern,
            Event::BindingJunctionWeakenedV1 { arc } => {
                if let Some(defense) = &mut self.player.defense {
                    defense.arcs[*arc].weak_junction = true;
                }
            }
            Event::Message { text } => self.message = text.clone(),
            Event::DuelStarted => {
                self.phase = Phase::Dueling;
                self.next_rival_tick = self.tick + 180;
            }
            Event::RivalProfilePinned { profile } => self.rival_profile = *profile,
            Event::TickAdvanced { tick } => self.tick = *tick,
            Event::Paused { paused } => self.paused = *paused,
            Event::ProjectileLaunched { projectile } => {
                self.next_projectile_id = self.next_projectile_id.max(projectile.id + 1);
                self.projectiles.push(projectile.clone());
            }
            Event::ProjectileResolved { id } => self.projectiles.retain(|p| p.id != *id),
            Event::ArcDamaged { actor, arc, damage } => {
                if let Some(defense) = &mut self.fighter_mut(*actor).defense {
                    defense.hit(*arc, *damage);
                }
            }
            Event::ArcRepaired { arc, material } => {
                if let Some(defense) = &mut self.player.defense {
                    defense.repair(*arc, *material);
                }
            }
            Event::RivalScheduled { tick } => {
                self.next_rival_tick = *tick;
                self.ai_failed_turn = None;
            }
            Event::EncounterEnded {
                player_won,
                breached_arc,
            } => {
                self.phase = if *player_won { Phase::Won } else { Phase::Lost };
                self.memory.encounters += 1;
                self.memory.player_wins += u32::from(*player_won);
                self.memory.braced_encounters += u32::from(self.braces > 0);
                self.memory.last_breached_arc = Some(*breached_arc);
                self.projectiles.clear();
                if let Some(apprenticeship) = &mut self.apprenticeship
                    && apprenticeship.diameter_bracing.is_none()
                {
                    apprenticeship.available_breach = Some(BreachLesson {
                        encounter: self.encounter,
                        player_won: *player_won,
                        breached_arc: *breached_arc,
                    });
                }
            }
            Event::TrainingLoadoutSelected { loadout } => {
                self.training_loadout = Some(*loadout);
                self.player.chalk = loadout.chalk_units();
            }
            Event::ChalkRefilled => self.player.chalk = self.training_chalk_capacity(),
            Event::Rematched => {
                let revision = self.revision;
                let encounter = self.encounter + 1;
                let memory = self.memory.clone();
                let last_streamed_stroke_id = self.last_streamed_stroke_id;
                let last_model_tactic = self.last_model_tactic;
                let apprenticeship = self.apprenticeship.clone();
                let training_loadout = self.training_loadout;
                let binding_pattern = self.binding_pattern;
                *self = Self {
                    revision,
                    encounter,
                    memory,
                    last_streamed_stroke_id,
                    last_model_tactic,
                    apprenticeship,
                    training_loadout,
                    binding_pattern,
                    ..Self::default()
                };
                self.player.chalk = self.training_chalk_capacity();
            }
        }
        self.revision += 1;
    }

    fn fighter_mut(&mut self, actor: Actor) -> &mut Fighter {
        match actor {
            Actor::Player => &mut self.player,
            Actor::Rival => &mut self.rival,
            Actor::System => panic!("system cannot own a fighter"),
        }
    }

    pub fn rival_observation(&self) -> RivalObservation {
        RivalObservation {
            revision: self.revision,
            encounter: self.encounter,
            tick: self.tick,
            player_weak_arc: self
                .player
                .defense
                .as_ref()
                .map(|defense| visible_weak_arc(defense, RIVAL_CENTER, false)),
            visible_braces: self.braces,
            memory: self.memory.clone(),
            visible_player_scouts: self
                .chalklings
                .iter()
                .filter(|c| c.owner == Actor::Player)
                .count(),
            legal_tactics: [
                Tactic::ProbeWeakArc,
                Tactic::PressureBrace,
                Tactic::SendChalkling,
            ]
            .into_iter()
            .filter(|tactic| {
                *tactic != Tactic::SendChalkling
                    || self
                        .chalklings
                        .iter()
                        .filter(|c| c.owner == Actor::Rival)
                        .count()
                        < MAX_CHALKLINGS_PER_ACTOR
            })
            .collect(),
            rival_profile: self.rival_profile,
            last_model_tactic: self.last_model_tactic,
            dialogue_context: None,
            spatial: None,
            training_turn: None,
        }
    }

    pub fn can_use_tool(&self, tool: Tool) -> bool {
        if tool == Tool::BindingTetherV1 {
            return self.binding_pattern.is_some();
        }
        if tool == Tool::Brace && self.binding_pattern.is_some() {
            return false;
        }
        tool != Tool::Brace
            || self
                .apprenticeship
                .as_ref()
                .is_none_or(|progress| progress.diameter_bracing.is_some())
    }

    fn remove_binding(&mut self, id: u64) {
        for fighter in [&mut self.player, &mut self.rival] {
            if let Some(layout) = fighter.defense.as_mut().and_then(|d| d.binding.as_mut()) {
                layout.links.retain(|link| link.scout_id != id);
            }
        }
    }
}

/// Deliberately excludes private inventory, credentials and tracking/room data.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RivalObservation {
    pub revision: u64,
    pub encounter: u32,
    pub tick: u64,
    pub player_weak_arc: Option<usize>,
    pub visible_braces: u32,
    pub visible_player_scouts: usize,
    pub memory: RivalMemory,
    pub legal_tactics: Vec<Tactic>,
    #[serde(default, skip_serializing_if = "RivalProfile::is_legacy")]
    pub rival_profile: RivalProfile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_model_tactic: Option<Tactic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialogue_context: Option<DialogueContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial: Option<Box<SpatialTacticObservation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub training_turn: Option<u64>,
}

/// Visible logical slate geometry at the observation tick, never room/location data.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SpatialTacticObservation {
    pub player_circle: VisibleCircle,
    pub scouts: Vec<VisibleScout>,
    pub candidates: Vec<VisibleTacticPath>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VisibleCircle {
    pub center: Vec2,
    pub radius: f32,
    pub arcs: Vec<VisibleArc>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VisibleArc {
    pub index: usize,
    pub point: Vec2,
    pub quality: f32,
    pub support: f32,
    pub remaining: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VisibleScout {
    pub id: u64,
    pub owner: Actor,
    pub position: Vec2,
    pub radius: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VisibleTacticPath {
    pub tactic: Tactic,
    pub from: Vec2,
    pub to: Vec2,
    pub target_arc: usize,
}

impl State {
    fn rival_tactic_path(&self, tactic: Tactic) -> Option<VisibleTacticPath> {
        let target = self.player.defense.as_ref()?;
        let target_arc = visible_weak_arc(target, RIVAL_CENTER, tactic == Tactic::PressureBrace);
        let to = target.point_on_arc(target_arc);
        let from = if tactic == Tactic::SendChalkling {
            let own = self.rival.defense.as_ref()?;
            own.center + (to - own.center).normalize() * (own.radius + 0.05)
        } else {
            RIVAL_CENTER
        };
        Some(VisibleTacticPath {
            tactic,
            from,
            to,
            target_arc,
        })
    }

    fn spatial_tactic_observation(&self, legal: &[Tactic]) -> Option<SpatialTacticObservation> {
        let circle = self.player.defense.as_ref()?;
        Some(SpatialTacticObservation {
            player_circle: VisibleCircle {
                center: circle.center,
                radius: circle.radius,
                arcs: circle
                    .arcs
                    .iter()
                    .enumerate()
                    .map(|(index, arc)| VisibleArc {
                        index,
                        point: circle.point_on_arc(index),
                        quality: arc.quality,
                        support: arc.support,
                        remaining: arc.remaining(),
                    })
                    .collect(),
            },
            scouts: self
                .chalklings
                .iter()
                .map(|scout| VisibleScout {
                    id: scout.id,
                    owner: scout.owner,
                    position: scout.position_at(self.tick),
                    radius: scout.radius,
                })
                .collect(),
            candidates: legal
                .iter()
                .filter_map(|tactic| self.rival_tactic_path(*tactic))
                .collect(),
        })
    }
}

impl Transaction {
    fn queue_ai(
        &mut self,
        kind: JobKind,
        prompt_version: &str,
        scheduled_tick: Option<u64>,
        memory: Option<&crate::memory::RivalMemorySummary>,
    ) -> Result<(), CommandError> {
        if ([CAMPAIGN_DIALOGUE_VERSION, CONVERSATION_DIALOGUE_VERSION].contains(&prompt_version)
            && memory.is_none())
            || kind == JobKind::DialogueReview
            || !prompt_matches_job(prompt_version, self.state.rival_profile, kind)
        {
            return Err(CommandError::Invalid(
                "unsupported AI prompt version".into(),
            ));
        }
        if self.state.ai_slots_used() >= 16 {
            return Err(CommandError::Invalid(
                "encounter AI request cap reached".into(),
            ));
        }
        if self.state.pending_ai.iter().any(|j| {
            j.kind == kind || (kind == JobKind::Dialogue && j.kind == JobKind::DialogueReview)
        }) {
            return Ok(());
        }
        if kind == JobKind::Tactic {
            let too_early = match scheduled_tick {
                Some(due) => {
                    if due != self.state.next_rival_tick
                        || self.state.tick >= due.saturating_add(TACTIC_GRACE_TICKS)
                        || self.state.ai_failed_turn == Some(due)
                    {
                        return Err(CommandError::Invalid(
                            "tactical turn is obsolete, expired or already failed".into(),
                        ));
                    }
                    self.state.tick.saturating_add(TACTIC_LOOKAHEAD_TICKS) < due
                }
                None => self.state.tick < self.state.next_rival_tick,
            };
            if self.state.phase != Phase::Dueling || self.state.paused || too_early {
                return Err(CommandError::WrongPhase);
            }
            if self.state.rival.chalk < 600 {
                return Err(CommandError::NoChalk);
            }
        }
        let mut observation = self.state.rival_observation();
        if spatial_tactic_version(prompt_version) {
            observation.spatial = self
                .state
                .spatial_tactic_observation(&observation.legal_tactics)
                .map(Box::new);
        }
        if prompt_version == GUIDED_DIALOGUE_VERSION || reviewed_generation(prompt_version) {
            let mut context = if prompt_version == CONVERSATION_DIALOGUE_VERSION {
                self.state
                    .conversation_context(memory.ok_or(CommandError::Stale)?)?
            } else {
                self.state.dialogue_context_for(prompt_version)
            };
            if let Some(memory) = memory {
                context
                    .evidence
                    .as_mut()
                    .expect("campaign evidence")
                    .accepted_memory = Some(Box::new(memory.clone()));
            }
            observation.dialogue_context = Some(context);
        }
        let job = AiJob {
            id: self.state.revision + 1,
            kind,
            prompt_version: prompt_version.into(),
            scheduled_tick,
            observation,
            proposal: None,
            revision: None,
        };
        self.enqueue_job(job)?;
        Ok(())
    }

    fn enqueue_job(&mut self, job: AiJob) -> Result<(), CommandError> {
        if self
            .state
            .ai_slots_used()
            .saturating_add(1 + job.followup_slots())
            > 16
        {
            return Err(CommandError::Invalid(
                "encounter AI request cap reached".into(),
            ));
        }
        self.emit(Event::AiRequested { job: Box::new(job) });
        Ok(())
    }

    fn queue_dialogue_followup(
        &mut self,
        kind: JobKind,
        version: &str,
        proposal: Option<DialogueProposal>,
        revision: Option<DialogueRevision>,
        memory: Option<&crate::memory::RivalMemorySummary>,
    ) -> Result<(), CommandError> {
        let mut observation = self.state.rival_observation();
        let mut context =
            if [CONVERSATION_DIALOGUE_VERSION, CONVERSATION_REVIEW_VERSION].contains(&version) {
                self.state
                    .conversation_context(memory.ok_or(CommandError::Stale)?)?
            } else {
                self.state.dialogue_context_for(version)
            };
        if let Some(memory) = memory {
            context
                .evidence
                .as_mut()
                .expect("campaign evidence")
                .accepted_memory = Some(Box::new(memory.clone()));
        }
        observation.dialogue_context = Some(context);
        self.enqueue_job(AiJob {
            id: self.state.revision + 1,
            kind,
            prompt_version: version.into(),
            scheduled_tick: None,
            observation,
            proposal: proposal.map(Box::new),
            revision: revision.map(Box::new),
        })
    }

    fn stroke_chunk(
        &mut self,
        stroke_id: u64,
        tool: Tool,
        index: u32,
        points: &[Vec2],
        finish: bool,
    ) -> Result<(), CommandError> {
        if self.state.paused || !matches!(self.state.phase, Phase::Preparing | Phase::Dueling) {
            return Err(CommandError::WrongPhase);
        }
        if tool == Tool::Erase || (points.is_empty() && !finish) {
            return Err(CommandError::Invalid("invalid deposition chunk".into()));
        }
        let stroke = match &self.state.pending_stroke {
            Some(stroke) if stroke.id == stroke_id && stroke.tool == tool => stroke.clone(),
            Some(_) => return Err(CommandError::Invalid("another stroke is active".into())),
            None if stroke_id > self.state.last_streamed_stroke_id && !points.is_empty() => {
                if self.state.player.chalk == 0 {
                    return Err(CommandError::NoChalk);
                }
                PendingStroke::new(stroke_id, tool)
            }
            None => return Err(CommandError::Invalid("unknown or reused stroke ID".into())),
        };
        if index != stroke.next_chunk || !stroke.accepts(points) {
            return Err(CommandError::Invalid(
                "out-of-order, invalid or oversized stroke chunk".into(),
            ));
        }
        let deposited = stroke.deposit(points, self.state.player.chalk);
        let spent = deposited.charged - stroke.charged;
        if spent > 0 {
            self.spend(Actor::Player, spent)?;
        }
        self.emit(Event::StrokeChunkAccepted {
            stroke_id,
            tool,
            index,
            points: deposited.points,
            length_nm: deposited.length_nm,
            charged: deposited.charged,
        });
        let complete = self.state.pending_stroke.as_ref().expect("accepted chunk");
        let reason = if deposited.exhausted {
            Some(StrokeEnd::Exhausted)
        } else if finish {
            Some(StrokeEnd::Completed)
        } else if complete.points.len() == MAX_STROKE_POINTS {
            Some(StrokeEnd::PointLimit)
        } else {
            None
        };
        if let Some(reason) = reason {
            let accepted = complete.points.clone();
            self.emit(Event::StrokeClosed { stroke_id, reason });
            match reason {
                StrokeEnd::Completed if accepted.len() >= 2 && stroke_length(&accepted) >= 0.005 => {
                    self.activate_stroke(tool, &accepted)?;
                }
                StrokeEnd::Completed => self.message("Mark too short to activate. Deposited chalk remains spent."),
                StrokeEnd::Exhausted => self.message("Chalk exhausted mid-stroke. The unfinished mark has no new magical effect."),
                StrokeEnd::PointLimit => self.message("Stroke point limit reached. Lift to draw another mark; deposited chalk remains spent."),
                _ => unreachable!("only completion, exhaustion or point limit closes a chunk"),
            }
        }
        Ok(())
    }

    fn spend(&mut self, actor: Actor, amount: u32) -> Result<(), CommandError> {
        if self.state.fighter_mut(actor).chalk < amount {
            return Err(CommandError::NoChalk);
        }
        self.emit(Event::ChalkSpent { actor, amount });
        Ok(())
    }

    fn draw(&mut self, tool: Tool, points: &[Vec2]) -> Result<(), CommandError> {
        if self.state.paused || !matches!(self.state.phase, Phase::Preparing | Phase::Dueling) {
            return Err(CommandError::WrongPhase);
        }
        if !valid_points(points) || points.len() < 2 || stroke_length(points) < 0.005 {
            return Err(CommandError::Invalid(
                "stroke must have finite, bounded distinct points".into(),
            ));
        }
        if tool == Tool::Erase {
            if self.state.phase != Phase::Preparing {
                return Err(CommandError::WrongPhase);
            }
            for scout in self.state.chalklings.clone() {
                if scout.owner == Actor::Player && matches!(scout.mode, ScoutMode::Bound { .. }) {
                    self.emit(Event::ScoutOrdered {
                        id: scout.id,
                        mode: ScoutMode::Held {
                            position: scout.position_at(self.state.tick),
                        },
                    });
                }
            }
            self.emit(Event::DefenseSet {
                actor: Actor::Player,
                defense: None,
            });
            self.message("Defense erased; deposited chalk is not refunded.");
            return Ok(());
        }
        let cost = (stroke_length(points) * 1000.0).ceil() as u32;
        // Truncate at the material boundary, preserving a visibly unfinished stroke.
        let budget = self.state.player.chalk.min(cost);
        if budget == 0 {
            return Err(CommandError::NoChalk);
        }
        let accepted = truncate_stroke(points, budget as f32 / 1000.0);
        self.spend(Actor::Player, budget)?;
        self.emit(Event::StrokeAccepted {
            tool,
            points: accepted.clone(),
        });
        if budget < cost {
            self.message(
                "Chalk exhausted mid-stroke. The unfinished mark has no new magical effect.",
            );
            return Ok(());
        }
        self.activate_stroke(tool, &accepted)
    }

    fn activate_stroke(&mut self, tool: Tool, accepted: &[Vec2]) -> Result<(), CommandError> {
        match tool {
            Tool::Circle | Tool::CircleSimpleV1 => {
                if self.state.player.defense.is_some() {
                    self.message("Repair the existing circle, or erase it during preparation.");
                    return Ok(());
                }
                let analysis =
                    if tool == Tool::CircleSimpleV1 || self.state.binding_pattern.is_some() {
                        Defense::analyze_simple_v1(accepted)
                    } else {
                        Defense::analyze(accepted)
                    };
                match analysis {
                    Ok(mut defense)
                        if defense.center.distance(PLAYER_CENTER) < 0.3
                            && defense.radius <= 0.6 =>
                    {
                        let source_feedback = self.state.binding_pattern.map(|_| {
                            let gap = accepted[0].distance(*accepted.last().expect("circle points"));
                            let limit = (defense.radius*0.12).max(0.012);
                            let mean = defense.arcs.iter().map(|a| a.quality).sum::<f32>()/ARC_COUNT as f32;
                            let warning = if gap >= limit*0.8 || mean <= 0.4 {
                                " Near a recognition cutoff: small input changes may change activation. Check the circle's endpoints and local shape."
                            } else { "" };
                            format!(" Gap {:.1}/{:.1} mm; geometrically weakest arc {}.{}",gap*1000.0,limit*1000.0,defense.weakest_arc(),warning)
                        });
                        defense.binding = self.state.binding_pattern.map(BindingLayout::new);
                        if defense.binding.is_some() {
                            defense.measure_curvature_v1();
                        }
                        self.emit(Event::DefenseSet {
                            actor: Actor::Player,
                            defense: Some(defense),
                        });
                        if self.state.binding_pattern.is_some() {
                            self.message(format!("Binding circle recognized. Draw scouts, then tether them at legal points. First tether chooses rotation; no physical guide diameters.{}",source_feedback.unwrap_or_default()));
                        } else {
                            self.message("Circle recognized. Colored arcs show local resistance. Add a diameter brace or begin.");
                        }
                    }
                    Ok(_) => {
                        self.message("Draw around the near marker, with radius at most 0.6 m.")
                    }
                    Err(error) => self.message(error.to_string()),
                }
            }
            Tool::Brace => {
                let Some(mut defense) = self.state.player.defense.clone() else {
                    self.message("Draw a closed circle first.");
                    return Ok(());
                };
                if defense.brace(accepted) {
                    self.emit(Event::DefenseSet {
                        actor: Actor::Player,
                        defense: Some(defense),
                    });
                    self.emit(Event::BraceAdded);
                    self.message("Diameter brace supports its endpoint arcs (demo adaptation).");
                } else {
                    self.message("Brace must be straight and cross the center between opposite circle edges.");
                }
            }
            Tool::BindingTetherV1 => self.bind_tether(accepted),
            Tool::Repair => {
                let Some(defense) = &self.state.player.defense else {
                    self.message("No circle to repair.");
                    return Ok(());
                };
                let arcs = defense.repair_lengths(accepted);
                let circumference_per_arc =
                    std::f32::consts::TAU * defense.radius / ARC_COUNT as f32;
                for (arc, length) in arcs {
                    self.emit(Event::ArcRepaired {
                        arc,
                        material: length / circumference_per_arc,
                    });
                }
                self.message("Material added to traced circle arcs; accumulated damage remains.");
            }
            Tool::Chalkling => {
                let Some(defense) = self.state.player.defense.as_ref() else {
                    self.message("Draw a defense before making a scout.");
                    return Ok(());
                };
                let sketch = match ScoutSketch::analyze(accepted) {
                    Ok(sketch) => sketch,
                    Err(error) => {
                        self.message(error.to_string());
                        return Ok(());
                    }
                };
                if sketch.center.distance(defense.center) > defense.radius + 0.2 {
                    self.message(if self.state.binding_pattern.is_some() {
                        "Draw scouts near your circle, then use a tether to bind them."
                    } else {
                        "Draw scouts near your circle. A brace endpoint binds a guard."
                    });
                    return Ok(());
                }
                if self
                    .state
                    .chalklings
                    .iter()
                    .filter(|c| c.owner == Actor::Player)
                    .count()
                    >= MAX_CHALKLINGS_PER_ACTOR
                {
                    self.message(
                        "Six scouts are already active. Command them before creating more.",
                    );
                    return Ok(());
                }
                let anchor = defense
                    .braces
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|p| p.distance(sketch.center) <= 0.075)
                    .min_by(|a, b| {
                        a.distance_squared(sketch.center)
                            .total_cmp(&b.distance_squared(sketch.center))
                    });
                let mode = if let Some(anchor) = anchor {
                    let arc = defense.arc_at(anchor);
                    if self.state.chalklings.iter().any(|c| {
                        c.owner == Actor::Player
                            && matches!(c.mode, ScoutMode::Bound { arc: a, .. } if a == arc)
                    }) {
                        self.message("That binding point already has a guard.");
                        return Ok(());
                    }
                    let position =
                        anchor + (anchor - defense.center).normalize() * (sketch.radius + 0.02);
                    ScoutMode::Bound { position, arc }
                } else {
                    let target = self.state.rival.defense.as_ref().expect("rival defense");
                    let arc = visible_weak_arc(target, sketch.center, false);
                    Chalkling::attack_mode(
                        sketch.center,
                        target.point_on_arc(arc),
                        arc,
                        self.state.tick,
                    )
                };
                self.spawn_scout(Actor::Player, sketch, mode);
                self.message(if self.state.binding_pattern.is_some() {"Scout created. Tether its outline to a legal circle point to bind it. Attack releases a guard; Hold stops a scout."}else{"Scout created. Guards bind at brace endpoints; Attack releases them, Hold stops them."});
            }
            Tool::RoundWave | Tool::SawWave => {
                if self.state.phase != Phase::Dueling {
                    self.message("Begin the duel before attacking.");
                    return Ok(());
                }
                let kind = if tool == Tool::RoundWave {
                    WaveKind::Round
                } else {
                    WaveKind::Saw
                };
                let profile = match WaveStroke::analyze(accepted, kind) {
                    Ok(profile) => profile,
                    Err(error) => {
                        self.message(error.to_string());
                        return Ok(());
                    }
                };
                let Some(player) = &self.state.player.defense else {
                    return Err(CommandError::WrongPhase);
                };
                if accepted[0].distance(player.center) > player.radius + 0.25 {
                    self.message("Begin attacks near your circle and draw toward Sera.");
                    return Ok(());
                }
                let target = self.state.rival.defense.as_ref().expect("rival defense");
                let from = accepted[0];
                let direction = profile.direction;
                if let Some(hit) = ray_circle(from, direction, target.center, target.radius) {
                    let arc = target.arc_at(hit);
                    self.launch(Actor::Player, tool, from, hit, arc);
                    self.message(
                        "Attack launched. Sera's local arc resistance determines the damage.",
                    );
                } else {
                    self.message(
                        "The attack missed Sera's circle. Aim the stroke toward its edge.",
                    );
                }
            }
            Tool::Erase => unreachable!(),
        }
        Ok(())
    }

    fn launch(&mut self, owner: Actor, tool: Tool, from: Vec2, to: Vec2, arc: usize) {
        let (damage, flight) = match tool {
            Tool::SawWave => (4.0, 42),
            _ => (3.0, 30),
        };
        self.emit(Event::ProjectileLaunched {
            projectile: Projectile {
                id: self.state.next_projectile_id,
                owner,
                tool,
                from,
                to,
                target_arc: arc,
                launched_tick: self.state.tick,
                impact_tick: self.state.tick + flight,
                damage,
            },
        });
    }

    fn move_clock(&mut self, tick: u64) {
        if self.state.tick != tick {
            self.emit(Event::TickAdvanced { tick });
        }
    }

    fn damage_arc(&mut self, actor: Actor, arc: usize, damage: f32) -> bool {
        self.emit(Event::ArcDamaged { actor, arc, damage });
        self.end_breach(actor, arc)
    }

    fn end_breach(&mut self, actor: Actor, arc: usize) -> bool {
        if self
            .state
            .fighter_mut(actor)
            .defense
            .as_ref()
            .is_some_and(|d| d.arcs[arc].remaining() <= 0.0)
        {
            let won = actor == Actor::Rival;
            self.emit(Event::EncounterEnded {
                player_won: won,
                breached_arc: arc,
            });
            self.message(format!(
                "{} Arc {arc} breached. Inspect the local damage, then rematch.",
                if won { "You won!" } else { "Sera won." }
            ));
            true
        } else {
            false
        }
    }

    fn bind_tether(&mut self, points: &[Vec2]) {
        let Some(mut defense) = self.state.player.defense.clone() else {
            self.message("Draw a binding circle before tethering a scout.");
            return;
        };
        let Some(layout) = &defense.binding else {
            self.message("Choose a binding circle in empty preparation first.");
            return;
        };
        let placement = match layout.place(&defense, points) {
            Ok(p) => p,
            Err(BindingError::OffPoint { arc }) => {
                let mut arcs = layout.illegal_contact_arcs(&defense, points);
                if arcs.is_empty() {
                    arcs.push(arc);
                }
                for arc in &arcs {
                    if !defense.arcs[*arc].weak_junction {
                        self.emit(Event::BindingJunctionWeakenedV1 { arc: *arc });
                    }
                    if self.state.phase == Phase::Dueling && self.end_breach(Actor::Player, *arc) {
                        self.message(format!("Sera won: off-point tether junction at arc {arc} reduced capacity below existing damage. Review the geometric breach, then rematch."));
                        return;
                    }
                }
                self.message(format!("Off-point tether contacts at arcs {arcs:?}. Local capacity is halved; repair adds material but does not erase the junction. Repeated contact does not halve it again."));
                return;
            }
            Err(error) => {
                self.message(error.to_string());
                return;
            }
        };
        let target = self
            .state
            .chalklings
            .iter()
            .filter(|scout| scout.owner == Actor::Player)
            .filter(|scout| !matches!(scout.mode, ScoutMode::Bound { .. }))
            .map(|scout| {
                (
                    scout,
                    crate::binding::outline_distance(
                        placement.tip,
                        scout.position_at(self.state.tick),
                        &scout.outline,
                    ),
                )
            })
            .filter(|(_, distance)| *distance <= crate::binding::RADIAL_TOLERANCE)
            .min_by(|(a, da), (b, db)| da.total_cmp(db).then(a.id.cmp(&b.id)))
            .map(|(scout, distance)| (scout.id, scout.position_at(self.state.tick), distance));
        let Some((id, position, distance)) = target else {
            self.message("End the tether on an unbound friendly scout's current outline; no binding was activated.");
            return;
        };
        let layout = defense.binding.as_mut().expect("source layout");
        layout.axis = Some(placement.axis);
        layout.links.push(BindingLink {
            scout_id: id,
            node: placement.node,
            arc: placement.arc,
            anchor: placement.anchor,
            stroke: points.to_vec(),
        });
        self.emit(Event::DefenseSet {
            actor: Actor::Player,
            defense: Some(defense),
        });
        self.emit(Event::ScoutOrdered {
            id,
            mode: ScoutMode::Bound {
                position,
                arc: placement.arc,
            },
        });
        let warning = if placement.near_cutoff || distance >= crate::binding::RADIAL_TOLERANCE * 0.8
        {
            " Near a recognition cutoff: check both endpoints."
        } else {
            ""
        };
        self.message(format!(
            "Scout bound at point {} (arc {}). Layout rotation is now fixed.{}",
            placement.node + 1,
            placement.arc,
            warning
        ));
    }

    fn wound_scout(&mut self, id: u64, damage: f32) {
        if !self.state.chalklings.iter().any(|c| c.id == id) {
            return;
        }
        self.emit(Event::ScoutWounded { id, damage });
        if self
            .state
            .chalklings
            .iter()
            .any(|c| c.id == id && c.health <= 0.0)
        {
            self.emit(Event::ScoutDestroyed { id });
        }
    }

    fn spawn_scout(&mut self, owner: Actor, sketch: ScoutSketch, mode: ScoutMode) {
        self.emit(Event::ScoutCreated {
            scout: Chalkling {
                id: self.state.next_chalkling_id,
                owner,
                outline: sketch.outline,
                radius: sketch.radius,
                health: SCOUT_HEALTH,
                mode,
                next_attack_tick: self.state.tick,
            },
        });
    }

    pub(crate) fn advance(&mut self, ticks: u32) {
        let end = self.state.tick.saturating_add(ticks as u64);
        // Evaluate collisions and attack timers at the fixed 60 Hz timebase. Positions
        // derive from immutable routes, avoiding integration drift and per-frame events.
        for tick in self.state.tick + 1..=end {
            let mut waves = self.state.projectiles.clone();
            waves.sort_by_key(|p| p.id);
            for wave in waves {
                let from = wave.position_at(tick - 1);
                let to = wave.position_at(tick);
                let spatial = |p: Vec2| crate::Vec3::new(p.x, 0.0, -p.y);
                let hit = self
                    .state
                    .chalklings
                    .iter()
                    .filter(|c| c.owner != wave.owner)
                    .filter_map(|scout| {
                        crate::physics::scout_interception(
                            spatial(from),
                            spatial(to),
                            spatial(scout.position_at(tick - 1)),
                            spatial(scout.position_at(tick)),
                            scout.radius + 0.006,
                        )
                        .map(|fraction| (fraction, scout.id))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                if let Some((_, id)) = hit {
                    self.move_clock(tick);
                    self.emit(Event::ProjectileResolved { id: wave.id });
                    self.wound_scout(id, wave.damage);
                    self.message(format!(
                        "Scout {id} intercepted a wave before it reached the circle."
                    ));
                } else if wave.impact_tick <= tick {
                    self.move_clock(tick);
                    self.emit(Event::ProjectileResolved { id: wave.id });
                    let target = if wave.owner == Actor::Player {
                        Actor::Rival
                    } else {
                        Actor::Player
                    };
                    if self.damage_arc(target, wave.target_arc, wave.damage) {
                        return;
                    }
                }
            }
            // Contact melee lets a bound guard fight an approaching scout. A shared
            // cooldown prevents one creature from striking several targets in one tick.
            let scouts = self.state.chalklings.clone();
            for (i, a) in scouts.iter().enumerate() {
                for b in &scouts[i + 1..] {
                    if a.owner == b.owner
                        || a.position_at(tick).distance(b.position_at(tick)) > a.radius + b.radius
                    {
                        continue;
                    }
                    let Some(current_a) = self.state.chalklings.iter().find(|c| c.id == a.id)
                    else {
                        continue;
                    };
                    let Some(current_b) = self.state.chalklings.iter().find(|c| c.id == b.id)
                    else {
                        continue;
                    };
                    let a_ready = current_a.next_attack_tick <= tick;
                    let b_ready = current_b.next_attack_tick <= tick;
                    if !a_ready && !b_ready {
                        continue;
                    }
                    self.move_clock(tick);
                    if a_ready {
                        self.emit(Event::ScoutAttackScheduled {
                            id: a.id,
                            tick: tick + MELEE_INTERVAL,
                        });
                        self.wound_scout(b.id, 1.0);
                    }
                    if b_ready {
                        self.emit(Event::ScoutAttackScheduled {
                            id: b.id,
                            tick: tick + MELEE_INTERVAL,
                        });
                        self.wound_scout(a.id, 1.0);
                    }
                }
            }
            for scout in self.state.chalklings.clone() {
                if scout.next_attack_tick > tick {
                    continue;
                }
                if let ScoutMode::Attacking {
                    target_arc,
                    arrival_tick,
                    ..
                } = scout.mode
                    && arrival_tick <= tick
                {
                    self.move_clock(tick);
                    self.emit(Event::ScoutAttackScheduled {
                        id: scout.id,
                        tick: tick + BITE_INTERVAL,
                    });
                    let target = if scout.owner == Actor::Player {
                        Actor::Rival
                    } else {
                        Actor::Player
                    };
                    if self.damage_arc(target, target_arc, BITE_DAMAGE) {
                        return;
                    }
                }
            }
        }
        self.move_clock(end);
    }

    pub(crate) fn rival_attack(&mut self, tactic: Tactic) -> Result<(), CommandError> {
        let path = self
            .state
            .rival_tactic_path(tactic)
            .ok_or(CommandError::WrongPhase)?;
        if tactic == Tactic::SendChalkling
            && self
                .state
                .chalklings
                .iter()
                .filter(|c| c.owner == Actor::Rival)
                .count()
                >= MAX_CHALKLINGS_PER_ACTOR
        {
            return Err(CommandError::Invalid("rival scout limit reached".into()));
        }
        let arc = path.target_arc;
        let to = path.to;
        self.spend(Actor::Rival, 600)?;
        if tactic == Tactic::SendChalkling {
            let from = path.from;
            let sketch = ScoutSketch::diamond(from);
            let mode = Chalkling::attack_mode(from, to, arc, self.state.tick);
            self.spawn_scout(Actor::Rival, sketch, mode);
        } else {
            let tool = if self.state.rival_profile == RivalProfile::CounterplayV1
                && tactic == Tactic::PressureBrace
            {
                Tool::SawWave
            } else {
                Tool::RoundWave
            };
            self.launch(Actor::Rival, tool, RIVAL_CENTER, to, arc);
        }
        self.emit(Event::RivalScheduled {
            tick: self.state.tick + 240,
        });
        if self.state.rival_profile == RivalProfile::CounterplayV1 {
            let response = match tactic {
                Tactic::ProbeWeakArc => "round wave: 3 damage, 30 ticks",
                Tactic::PressureBrace => "saw wave: 4 damage, 42 ticks, prefers unsupported arcs",
                Tactic::SendChalkling => "moving scout: 3 HP, repeated local bites",
            };
            self.message(format!(
                "Sera targets arc {arc}: {tactic:?} ({response}). Repair or intercept the attack."
            ));
        } else {
            self.message(format!(
                "Sera targets arc {arc}: {tactic:?}. Repair it or breach her circle first."
            ));
        }
        Ok(())
    }
}

/// Circle-facing arcs only: attacks may not phase through the front to hit the back.
fn visible_weak_arc(defense: &Defense, from: Vec2, prefer_unsupported: bool) -> usize {
    let visible = |index: usize| {
        let point = defense.point_on_arc(index);
        (point - defense.center).dot(from - point) >= -1e-6
    };
    let choose = |unsupported: bool| {
        defense
            .arcs
            .iter()
            .enumerate()
            .filter(|(i, arc)| visible(*i) && (!unsupported || arc.support == 0.0))
            .min_by(|a, b| a.1.remaining().total_cmp(&b.1.remaining()))
            .map(|(i, _)| i)
    };
    choose(prefer_unsupported)
        .or_else(|| choose(false))
        .unwrap_or_else(|| defense.weakest_arc())
}

fn truncate_stroke(points: &[Vec2], mut length: f32) -> Vec<Vec2> {
    let mut result = vec![points[0]];
    for pair in points.windows(2) {
        let segment = pair[0].distance(pair[1]);
        if segment <= length {
            result.push(pair[1]);
            length -= segment;
        } else {
            if segment > 0.0 {
                result.push(pair[0].lerp(pair[1], length / segment));
            }
            break;
        }
    }
    result
}

fn ray_circle(from: Vec2, direction: Vec2, center: Vec2, radius: f32) -> Option<Vec2> {
    let direction = direction.try_normalize()?;
    let relative = from - center;
    let b = relative.dot(direction);
    let determinant = b * b - (relative.length_squared() - radius * radius);
    if determinant < 0.0 {
        return None;
    }
    let distance = -b - determinant.sqrt();
    if distance < 0.0 {
        return None;
    }
    Some(from + direction * distance)
}
