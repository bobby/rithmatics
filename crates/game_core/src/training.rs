//! Versioned tutorial timing. Geometry/material rules remain in the shared simulator.
//! Wall time is supplied as bounded commands; thinking never advances combat physics.
use crate::{ai::*, simulation::*, stroke::StrokeEnd};
use serde::{Deserialize, Serialize};

pub use crate::ai::TRAINING_TACTIC_VERSION as TACTIC_VERSION;
pub const RESOLUTION_TICKS: u32 = 120;
pub const THINK_MIN_TICKS: u32 = 90;
pub const THINK_MAX_TICKS: u32 = 600;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Stage {
    Practice,
    Preparation,
    PreparationFailed,
    PlayerTurn,
    RivalTurn,
    Resolution,
    Outcome,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Training {
    pub stage: Stage,
    pub remaining_ticks: u32,
    pub turn_id: u64,
    pub action_used: bool,
    pub next_actor: Actor,
    pub thinking_ticks: u32,
    pub model_failed: bool,
    pub conceded: bool,
    pub action_summary: String,
    pub effects: Vec<String>,
}

impl Default for Training {
    fn default() -> Self {
        Self {
            stage: Stage::Practice,
            remaining_ticks: 0,
            turn_id: 0,
            action_used: false,
            next_actor: Actor::Player,
            thinking_ticks: 0,
            model_failed: false,
            conceded: false,
            action_summary: String::new(),
            effects: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrainingCommand {
    Enable,
    StartPreparation { seconds: u32 },
    Practice,
    EndTurn,
    Advance { ticks: u32 },
    QueueTactic,
    Fallback,
}

pub fn tool_available(state: &State, tool: Tool) -> bool {
    let Some(training) = &state.training else {
        return state.can_use_tool(tool);
    };
    if state.paused || !state.can_use_tool(tool) {
        return false;
    }
    match training.stage {
        Stage::Practice | Stage::Preparation => !matches!(tool, Tool::RoundWave | Tool::SawWave),
        Stage::PlayerTurn => {
            !training.action_used
                && !matches!(tool, Tool::Circle | Tool::CircleSimpleV1 | Tool::Erase)
        }
        _ => false,
    }
}

fn set(tx: &mut Transaction, training: Training) {
    tx.emit(Event::TrainingChangedV1 { training });
}
fn retire(tx: &mut Transaction) {
    for job in tx.state.pending_ai.clone() {
        tx.emit(Event::AiExpired { job_id: job.id });
    }
}
fn cancel_contact(tx: &mut Transaction) {
    if let Some(stroke) = &tx.state.pending_stroke {
        tx.emit(Event::StrokeClosed {
            stroke_id: stroke.id,
            reason: StrokeEnd::Interrupted,
        });
    }
}
fn reset(tx: &mut Transaction) {
    retire(tx);
    cancel_contact(tx);
    tx.emit(Event::TrainingBoardResetV1 {
        next_encounter: matches!(tx.state.phase, Phase::Won | Phase::Lost),
    });
    tx.emit(Event::Paused { paused: false });
}
fn resolve(tx: &mut Transaction, next_actor: Actor) {
    let mut t = tx.state.training.clone().expect("training enabled");
    t.stage = Stage::Resolution;
    let summary = tx.state.message.replace(
        "Repair or intercept the attack.",
        "Inspect the result after resolution; repair or add a guard on your next turn.",
    );
    if summary != tx.state.message {
        tx.message(summary.clone());
    }
    t.action_summary = summary;
    t.effects.clear();
    t.next_actor = next_actor;
    t.remaining_ticks = RESOLUTION_TICKS;
    set(tx, t);
}
fn legacy(tx: &mut Transaction, request: &Request) -> Result<(), CommandError> {
    let request = Request {
        expected_revision: tx.state.revision,
        ..request.clone()
    };
    for event in tx.state.decide_legacy(&request)? {
        tx.emit(event);
    }
    Ok(())
}

pub(crate) fn decide(state: &State, request: &Request) -> Result<Vec<Event>, CommandError> {
    if request.expected_revision != state.revision {
        return Err(CommandError::Stale);
    }
    let mut tx = Transaction {
        state: state.clone(),
        events: Vec::new(),
    };
    if let Command::TrainingV1(command) = &request.command {
        let player_command = matches!(
            command,
            TrainingCommand::Enable
                | TrainingCommand::StartPreparation { .. }
                | TrainingCommand::Practice
                | TrainingCommand::EndTurn
        );
        if request.actor
            != if player_command {
                Actor::Player
            } else {
                Actor::System
            }
        {
            return Err(CommandError::Unauthorized);
        }
        if *command == TrainingCommand::Enable {
            if state.training.is_some() {
                return Ok(Vec::new());
            }
            if state.phase != Phase::Preparing
                || state.player.defense.is_some()
                || state.pending_stroke.is_some()
                || !state.chalklings.is_empty()
                || !state.pending_ai.is_empty()
            {
                return Err(CommandError::WrongPhase);
            }
            set(&mut tx, Training::default());
            tx.message("Practice: draw a defense without enemy attacks. Start duel clears practice chalk and starts timed preparation.");
            return Ok(tx.events);
        }
        let mut t = state.training.clone().ok_or(CommandError::WrongPhase)?;
        match command {
            TrainingCommand::Enable => unreachable!(),
            TrainingCommand::StartPreparation { seconds } => {
                if !matches!(
                    t.stage,
                    Stage::Practice | Stage::PreparationFailed | Stage::Outcome
                ) {
                    return Err(CommandError::WrongPhase);
                }
                if !(5..=120).contains(seconds) {
                    return Err(CommandError::Invalid(
                        "Preparation must be 5..120 seconds.".into(),
                    ));
                }
                reset(&mut tx);
                t.stage = Stage::Preparation;
                t.conceded = false;
                t.action_summary.clear();
                t.effects.clear();
                t.remaining_ticks = seconds * 60;
                t.action_used = false;
                t.model_failed = false;
                set(&mut tx, t);
                tx.message("Preparation: draw a closed circle before the countdown ends. Combat starts automatically; supplies have been refilled.");
            }
            TrainingCommand::Practice => {
                if state.phase == Phase::Dueling {
                    return Err(CommandError::Invalid(
                        "Concede or finish the duel before returning to practice.".into(),
                    ));
                }
                reset(&mut tx);
                t.stage = Stage::Practice;
                t.conceded = false;
                t.action_summary.clear();
                t.effects.clear();
                t.remaining_ticks = 0;
                t.action_used = false;
                set(&mut tx, t);
                tx.message("Practice: board cleared and training chalk refilled. No duel outcome or reward was recorded.");
            }
            TrainingCommand::EndTurn => {
                if state.paused || t.stage != Stage::PlayerTurn || state.pending_stroke.is_some() {
                    return Err(CommandError::WrongPhase);
                }
                retire(&mut tx);
                resolve(&mut tx, Actor::Rival);
                tx.message(if t.action_used {
                    "Resolving your action…"
                } else {
                    "You passed. Resolving ongoing effects…"
                });
            }
            TrainingCommand::Advance { ticks } => {
                if *ticks == 0 || *ticks > 120 {
                    return Err(CommandError::Invalid(
                        "Training tick batch must be 1..120.".into(),
                    ));
                }
                if state.paused {
                    return Ok(Vec::new());
                }
                match t.stage {
                    Stage::Preparation => {
                        t.remaining_ticks = t.remaining_ticks.saturating_sub(*ticks);
                        if t.remaining_ticks == 0 {
                            cancel_contact(&mut tx);
                            retire(&mut tx);
                            if tx.state.player.defense.is_some() {
                                tx.emit(Event::RivalProfilePinned {
                                    profile: RivalProfile::CounterplayV1,
                                });
                                tx.emit(Event::DuelStarted);
                                t.stage = Stage::PlayerTurn;
                                t.turn_id += 1;
                                tx.message("Your turn: one successful action, then End turn. Take your time; combat advances only during resolution.");
                            } else {
                                t.stage = Stage::PreparationFailed;
                                tx.message("Preparation incomplete: no valid closed circle. Retry preparation or return to practice; no duel loss was recorded.");
                            }
                        }
                        set(&mut tx, t);
                    }
                    Stage::Resolution => {
                        let ticks = (*ticks).min(t.remaining_ticks);
                        tx.advance(ticks);
                        for event in &tx.events {
                            let effect = match event {
                                Event::ArcDamaged { actor, arc, damage } => {
                                    let fighter = if *actor == Actor::Player {
                                        &tx.state.player
                                    } else {
                                        &tx.state.rival
                                    };
                                    let remaining = fighter
                                        .defense
                                        .as_ref()
                                        .map_or(0.0, |d| d.arcs[*arc].remaining());
                                    Some(format!(
                                        "{actor:?} circle · arc {arc}: {damage:.1} damage, {remaining:.1} resistance left"
                                    ))
                                }
                                Event::ScoutWounded { id, damage } => {
                                    Some(format!("Chalkling {id}: {damage:.1} damage"))
                                }
                                Event::ScoutDestroyed { id } => {
                                    Some(format!("Chalkling {id} destroyed"))
                                }
                                _ => None,
                            };
                            if let Some(effect) = effect {
                                t.effects.push(effect);
                            }
                        }
                        if t.effects.len() > 8 {
                            t.effects.drain(..t.effects.len() - 8);
                        }
                        t.remaining_ticks -= ticks;
                        if tx.state.phase != Phase::Dueling {
                            retire(&mut tx);
                            t.stage = Stage::Outcome;
                            t.remaining_ticks = 0;
                        } else if t.remaining_ticks == 0 {
                            t.turn_id += 1;
                            t.action_used = false;
                            t.thinking_ticks = 0;
                            t.model_failed = false;
                            t.stage = if t.next_actor == Actor::Player {
                                Stage::PlayerTurn
                            } else {
                                Stage::RivalTurn
                            };
                            tx.message(if t.stage == Stage::PlayerTurn { "Your turn: choose one action or pass. Inspect damage before drawing." }
                                else { "Sera is thinking… You can inspect your circle; drawing returns on your turn." });
                        }
                        set(&mut tx, t);
                    }
                    Stage::RivalTurn => {
                        t.thinking_ticks =
                            t.thinking_ticks.saturating_add(*ticks).min(THINK_MAX_TICKS);
                        if t.thinking_ticks == THINK_MAX_TICKS {
                            retire(&mut tx);
                            t.model_failed = true;
                        }
                        set(&mut tx, t);
                    }
                    _ => return Ok(Vec::new()),
                }
            }
            TrainingCommand::QueueTactic => {
                if state.paused
                    || t.stage != Stage::RivalTurn
                    || t.model_failed
                    || t.thinking_ticks >= THINK_MAX_TICKS
                    || state.ai_slots_used() >= 16
                {
                    return Err(CommandError::WrongPhase);
                }
                if state.pending_ai.iter().any(|j| j.kind == JobKind::Tactic) {
                    return Ok(Vec::new());
                }
                let mut observation = state.rival_observation();
                observation.training_turn = Some(t.turn_id);
                tx.emit(Event::AiRequested {
                    job: Box::new(AiJob {
                        id: state.revision + 1,
                        kind: JobKind::Tactic,
                        prompt_version: TACTIC_VERSION.into(),
                        scheduled_tick: None,
                        observation,
                        proposal: None,
                        revision: None,
                    }),
                });
            }
            TrainingCommand::Fallback => {
                if state.paused || t.stage != Stage::RivalTurn || t.thinking_ticks < THINK_MIN_TICKS
                {
                    return Err(CommandError::WrongPhase);
                }
                retire(&mut tx);
                if state.rival.chalk >= 600 {
                    let tactic = if state.braces > 0 {
                        Tactic::PressureBrace
                    } else {
                        Tactic::ProbeWeakArc
                    };
                    tx.rival_attack(tactic)?;
                } else {
                    tx.message("Sera passes: her training chalk is exhausted.");
                }
                let prefix = if t.model_failed {
                    "Model unavailable; scripted fallback. "
                } else {
                    "Scripted move. "
                };
                tx.message(format!("{prefix}{}", tx.state.message));
                resolve(&mut tx, Actor::Player);
            }
        }
        return Ok(tx.events);
    }
    let mut t = state.training.clone().ok_or(CommandError::WrongPhase)?;
    match &request.command {
        Command::Draw { tool, .. } | Command::StrokeChunk { tool, .. } => {
            if !tool_available(state, *tool) {
                return Err(CommandError::WrongPhase);
            }
            legacy(&mut tx, request)?;
            let activated = tx.events.iter().any(|e| {
                matches!(
                    e,
                    Event::DefenseSet { .. }
                        | Event::BraceAdded
                        | Event::ArcRepaired { .. }
                        | Event::ProjectileLaunched { .. }
                        | Event::ScoutCreated { .. }
                        | Event::ScoutOrdered { .. }
                )
            });
            if activated && t.stage == Stage::PlayerTurn {
                t.action_used = true;
                retire(&mut tx);
                set(&mut tx, t);
            }
        }
        Command::OrderScouts { .. } => {
            if state.pending_stroke.is_some() {
                return Err(CommandError::Invalid(
                    "Finish or cancel drawing before ordering scouts.".into(),
                ));
            }
            if state.paused
                || !matches!(
                    t.stage,
                    Stage::Practice | Stage::Preparation | Stage::PlayerTurn
                )
                || (t.stage == Stage::PlayerTurn && t.action_used)
            {
                return Err(CommandError::WrongPhase);
            }
            legacy(&mut tx, request)?;
            if t.stage == Stage::PlayerTurn {
                t.action_used = true;
                retire(&mut tx);
                set(&mut tx, t);
            }
        }
        Command::CompleteAi { result }
            if state
                .pending_ai
                .iter()
                .any(|j| j.id == result.job_id && j.prompt_version == TACTIC_VERSION) =>
        {
            if request.actor != Actor::System {
                return Err(CommandError::Unauthorized);
            }
            let job = state
                .pending_ai
                .iter()
                .find(|j| j.id == result.job_id)
                .expect("matched job");
            if state.paused
                || t.stage != Stage::RivalTurn
                || t.thinking_ticks < THINK_MIN_TICKS
                || t.thinking_ticks >= THINK_MAX_TICKS
                || job.observation.training_turn != Some(t.turn_id)
                || job.observation.encounter != state.encounter
                || job.observation.tick != state.tick
                || !result.valid_for(job)
            {
                return Err(CommandError::Stale);
            }
            let ModelOutput::Tactic { tactic } = result.output else {
                return Err(CommandError::Stale);
            };
            tx.rival_attack(tactic)?;
            tx.emit(Event::AiCompleted {
                result: result.clone(),
            });
            resolve(&mut tx, Actor::Player);
        }
        Command::ExpireAi { job_id } => {
            let tactic = state
                .pending_ai
                .iter()
                .any(|j| j.id == *job_id && j.kind == JobKind::Tactic);
            legacy(&mut tx, request)?;
            if tactic {
                t.model_failed = true;
                set(&mut tx, t);
            }
        }
        Command::QueueRivalConversationV1 { .. }
        | Command::QueueCampaignDialogue { .. }
        | Command::QueueAi {
            kind: JobKind::Dialogue,
        }
        | Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            ..
        } => {
            // Existing dialogue contracts describe realtime teaching. Retain post-duel
            // reflection only until a turn-aware teaching contract is assessed.
            if t.stage != Stage::Outcome {
                return Err(CommandError::WrongPhase);
            }
            legacy(&mut tx, request)?;
        }
        Command::CompleteAi { result } => {
            if matches!(result.output, ModelOutput::Tactic { .. }) {
                return Err(CommandError::Stale);
            }
            legacy(&mut tx, request)?;
        }
        Command::CancelStroke { .. } | Command::SetPaused { .. } | Command::StudyBreach { .. } => {
            legacy(&mut tx, request)?
        }
        Command::SelectTrainingLoadout { .. } | Command::SelectBindingPatternV1 { .. } => {
            if !matches!(
                t.stage,
                Stage::Practice | Stage::Preparation | Stage::PreparationFailed | Stage::Outcome
            ) {
                return Err(CommandError::WrongPhase);
            }
            legacy(&mut tx, request)?;
        }
        Command::Refill => {
            if !matches!(
                t.stage,
                Stage::Practice | Stage::PreparationFailed | Stage::Outcome
            ) {
                return Err(CommandError::WrongPhase);
            }
            legacy(&mut tx, request)?;
        }
        Command::Concede => {
            retire(&mut tx);
            cancel_contact(&mut tx);
            legacy(&mut tx, request)?;
            tx.emit(Event::Paused { paused: false });
            t.stage = Stage::Outcome;
            t.conceded = true;
            set(&mut tx, t);
        }
        _ => return Err(CommandError::WrongPhase),
    }
    if matches!(tx.state.phase, Phase::Won | Phase::Lost)
        && tx
            .state
            .training
            .as_ref()
            .is_some_and(|t| t.stage != Stage::Outcome)
    {
        retire(&mut tx);
        let mut t = tx.state.training.clone().expect("training enabled");
        t.stage = Stage::Outcome;
        t.remaining_ticks = 0;
        set(&mut tx, t);
    }
    Ok(tx.events)
}

/// Clients call after polling results and supplying elapsed training ticks.
pub fn next_command(state: &State, models: bool) -> Option<(Actor, Command)> {
    let t = state.training.as_ref()?;
    if state.paused || t.stage != Stage::RivalTurn {
        return None;
    }
    let pending = state.pending_ai.iter().any(|j| j.kind == JobKind::Tactic);
    let command = if models
        && !t.model_failed
        && !pending
        && state.ai_slots_used() < 16
        && t.thinking_ticks < THINK_MAX_TICKS
    {
        TrainingCommand::QueueTactic
    } else if t.thinking_ticks >= THINK_MIN_TICKS
        && (!models || t.model_failed || (!pending && state.ai_slots_used() >= 16))
    {
        TrainingCommand::Fallback
    } else {
        return None;
    };
    Some((Actor::System, Command::TrainingV1(command)))
}
