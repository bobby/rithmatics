//! Explicit rival conversation purpose and accepted historical anchor. No I/O or new rewards.
use crate::{
    dialogue::{DialogueContext, LessonId, LessonOption},
    memory::{LearnedTechnique, RecordedOutcome, RivalMemorySummary, Sourced},
    simulation::{CommandError, Phase, State},
};
use serde::{Deserialize, Serialize};

pub const CONVERSATION_CATALOG_VERSION: &str = "dialogue-evidence-v4";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversationIntent {
    Teaching,
    Reflection,
    Rematch,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConversationAnchor {
    Outcome(RecordedOutcome),
    Learning(LearnedTechnique),
}

impl ConversationAnchor {
    pub fn fact(&self) -> String {
        match self {
            Self::Outcome(RecordedOutcome::Breach(source)) => {
                if source.player_won {
                    format!(
                        "In duel {}, you won when Sera's circle breached at arc {}.",
                        source.encounter, source.breached_arc
                    )
                } else {
                    format!(
                        "In duel {}, you lost when your circle breached at arc {}.",
                        source.encounter, source.breached_arc
                    )
                }
            }
            Self::Outcome(RecordedOutcome::Concession { encounter }) => format!(
                "In duel {encounter}, you conceded; that outcome was not a recorded circle breach."
            ),
            Self::Learning(learned) => format!(
                "You learned diameter bracing by studying duel {}'s recorded breach at arc {}.",
                learned.source.encounter, learned.source.breached_arc
            ),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConversationEvidence {
    pub intent: ConversationIntent,
    pub phase: Phase,
    /// Authoritative training pause flag, not sensor/focus/hand availability.
    pub paused: bool,
    pub anchor: Option<Sourced<ConversationAnchor>>,
    /// Separate from selectable observations: current semantic evidence must remain fresh.
    pub current_facts: Vec<String>,
    /// Reflection/rematch advice; Teaching uses its chosen applicable lesson instead.
    pub next_action: Option<LessonOption>,
}

impl State {
    pub(crate) fn conversation_context(
        &self,
        memory: &RivalMemorySummary,
    ) -> Result<DialogueContext, CommandError> {
        let mut context = self.dialogue_context_for(crate::ai::CAMPAIGN_DIALOGUE_VERSION);
        context.catalog_version = CONVERSATION_CATALOG_VERSION.into();
        let intent = match self.phase {
            Phase::Won | Phase::Lost => ConversationIntent::Reflection,
            Phase::Preparing if memory.completed_encounters > 0 => ConversationIntent::Rematch,
            _ => ConversationIntent::Teaching,
        };
        let next_action = context
            .lessons
            .first()
            .cloned()
            .ok_or(CommandError::WrongPhase)?;
        let current_facts = if intent == ConversationIntent::Teaching {
            Vec::new()
        } else {
            context.facts.clone()
        };
        let anchor = if intent == ConversationIntent::Teaching {
            None
        } else {
            let outcome = memory.recent_outcomes.last().map(|s| Sourced {
                event_sequence: s.event_sequence,
                value: ConversationAnchor::Outcome(s.value.clone()),
            });
            let learning = memory.learning_event.as_ref().map(|s| Sourced {
                event_sequence: s.event_sequence,
                value: ConversationAnchor::Learning(s.value.clone()),
            });
            let selected = outcome
                .into_iter()
                .chain(learning)
                .max_by_key(|s| s.event_sequence)
                .ok_or(CommandError::WrongPhase)?;
            // Only history can be selected as the observation for a reflective conversation.
            context.facts = vec![selected.value.fact()];
            let (id, purpose) = if intent == ConversationIntent::Reflection {
                (
                    LessonId::ReflectEncounter,
                    "Reflect on this specific accepted event",
                )
            } else {
                (
                    LessonId::PlanRematch,
                    "Connect this specific accepted event to preparation for the rematch",
                )
            };
            context.lessons = vec![LessonOption {
                id,
                guidance: format!(
                    "{purpose}. Substantively recall the supplied anchor, including its duel and arc when present; generic advice alone is insufficient. Then, if useful: {}",
                    next_action.guidance
                ),
            }];
            Some(selected)
        };
        context.review_invariants.push(format!("Current phase is {:?}; training paused is {}. Do not assert a pause, resumption or return from a break unless paused is true. Preparation does not mean paused. Historical outcomes and Study sources never imply current combat is underway.", self.phase, self.paused));
        context.review_invariants.push("For Reflection/Rematch, the prose itself must recall the exact pinned anchor with its duel and arc when present, not merely select it in the observation field and give generic advice. Keep learning, outcomes and concessions distinct. Do not invent motives, prior conversations, changed tactics, memories beyond evidence, or new rewards. Only the separately accepted Study action grants knowledge. Current advice must respect next_action and tool availability.".into());
        if intent == ConversationIntent::Teaching {
            context.facts.push(
                if self.paused {
                    "Training is paused."
                } else {
                    "Training is not paused."
                }
                .into(),
            );
        }
        let evidence = context.evidence.as_mut().expect("campaign evidence");
        evidence.accepted_memory = Some(Box::new(memory.clone()));
        evidence.conversation = Some(Box::new(ConversationEvidence {
            intent,
            phase: self.phase,
            paused: self.paused,
            anchor,
            current_facts,
            next_action: (intent != ConversationIntent::Teaching).then_some(next_action),
        }));
        Ok(context)
    }
}
