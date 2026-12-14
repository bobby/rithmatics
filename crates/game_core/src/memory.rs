//! Bounded public memory derived from complete, accepted event history, never model prose.
use crate::{dialogue::BracingAccess, simulation::*};
use serde::{Deserialize, Serialize};

pub const MEMORY_VERSION: &str = "accepted-rival-memory-v1";
pub const RECENT_OUTCOMES: usize = 3;

/// Zero-based event position in one complete domain stream, including unselected events.
/// This is neither a command ID nor a global/player identity.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Sourced<T> {
    pub event_sequence: u64,
    pub value: T,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecordedOutcome {
    Breach(BreachLesson),
    Concession { encounter: u32 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LearnedTechnique {
    pub learner: Actor,
    pub technique: Technique,
    pub source: BreachLesson,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RivalMemorySummary {
    pub version: String,
    pub owner: Actor,
    pub history_event_count: u64,
    pub current_encounter: u32,
    pub completed_encounters: u32,
    pub player_wins: u32,
    pub player_breached_losses: u32,
    pub player_concessions: u32,
    pub last_breach: Option<Sourced<BreachLesson>>,
    pub diameter_bracing: BracingAccess,
    pub learning_event: Option<Sourced<LearnedTechnique>>,
    pub recent_outcomes: Vec<Sourced<RecordedOutcome>>,
}

impl RivalMemorySummary {
    /// Input must be the entire already-accepted stream from its beginning, in order.
    /// Projection does not validate imported events or infer absent/unknown Rival progression.
    pub fn from_accepted_events<'a>(events: impl IntoIterator<Item = &'a Event>) -> Self {
        let mut summary = Self {
            version: MEMORY_VERSION.into(),
            owner: Actor::Player,
            history_event_count: 0,
            current_encounter: 1,
            completed_encounters: 0,
            player_wins: 0,
            player_breached_losses: 0,
            player_concessions: 0,
            last_breach: None,
            diameter_bracing: BracingAccess::UnrestrictedLegacy,
            learning_event: None,
            recent_outcomes: Vec::new(),
        };
        for event in events {
            summary.observe_accepted_event(event);
        }
        summary
    }

    /// Incremental form for authoritative journal-prefix validation; same accepted-stream contract.
    pub fn observe_accepted_event(&mut self, event: &Event) {
        let summary = self;
        let event_sequence = summary.history_event_count;
        summary.history_event_count = event_sequence + 1;
        let outcome = match event {
            Event::ApprenticeshipStarted => {
                summary.diameter_bracing = BracingAccess::Locked;
                summary.learning_event = None;
                None
            }
            Event::TechniqueLearned {
                technique: Technique::DiameterBracing,
                source,
            } if !matches!(summary.diameter_bracing, BracingAccess::UnrestrictedLegacy) => {
                summary.diameter_bracing = BracingAccess::Learned(source.clone());
                summary.learning_event = Some(Sourced {
                    event_sequence,
                    value: LearnedTechnique {
                        learner: Actor::Player,
                        technique: Technique::DiameterBracing,
                        source: source.clone(),
                    },
                });
                None
            }
            Event::EncounterEnded {
                player_won,
                breached_arc,
            } => {
                summary.completed_encounters += 1;
                summary.player_wins += u32::from(*player_won);
                summary.player_breached_losses += u32::from(!player_won);
                let source = BreachLesson {
                    encounter: summary.current_encounter,
                    player_won: *player_won,
                    breached_arc: *breached_arc,
                };
                summary.last_breach = Some(Sourced {
                    event_sequence,
                    value: source.clone(),
                });
                Some(RecordedOutcome::Breach(source))
            }
            Event::EncounterConceded => {
                summary.completed_encounters += 1;
                summary.player_concessions += 1;
                Some(RecordedOutcome::Concession {
                    encounter: summary.current_encounter,
                })
            }
            Event::Rematched
            | Event::TrainingBoardResetV1 {
                next_encounter: true,
            } => {
                summary.current_encounter += 1;
                None
            }
            _ => None,
        };
        if let Some(value) = outcome {
            summary.recent_outcomes.push(Sourced {
                event_sequence,
                value,
            });
            if summary.recent_outcomes.len() > RECENT_OUTCOMES {
                summary.recent_outcomes.remove(0);
            }
        }
    }
}
