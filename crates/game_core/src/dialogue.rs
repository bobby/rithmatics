//! Versioned teaching facts and applicable rules. No provider or engine I/O.
use crate::{
    chalkling::{MAX_CHALKLINGS_PER_ACTOR, ScoutMode},
    simulation::*,
};
use serde::{Deserialize, Serialize};

pub const LESSON_CATALOG_VERSION: &str = "demo-lessons-v1";
pub const REVIEWED_LESSON_CATALOG_VERSION: &str = "demo-lessons-v2";
pub const BINDING_LESSON_CATALOG_VERSION: &str = "binding-lessons-v1";
pub const BINDING_REVIEW_CATALOG_VERSION: &str = "binding-review-v1";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum LessonId {
    DrawCircle,
    StartDuel,
    RepairLocalArc,
    DiameterBracing,
    BindGuard,
    BindSourceGuard,
    MakeScout,
    AimWave,
    ReviewBreach,
    StudyBreach,
    Rematch,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LessonOption {
    pub id: LessonId,
    pub guidance: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DialogueContext {
    pub catalog_version: String,
    pub facts: Vec<String>,
    pub lessons: Vec<LessonOption>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review_invariants: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DialogueSource {
    pub catalog_version: String,
    pub observation: String,
    pub lesson: LessonOption,
}

impl DialogueContext {
    pub fn source(&self, observation: &str, lesson: LessonId) -> Option<DialogueSource> {
        if ![
            LESSON_CATALOG_VERSION,
            REVIEWED_LESSON_CATALOG_VERSION,
            BINDING_LESSON_CATALOG_VERSION,
            BINDING_REVIEW_CATALOG_VERSION,
        ]
        .contains(&self.catalog_version.as_str())
            || !self.facts.iter().any(|fact| fact == observation)
        {
            return None;
        }
        let lesson = self
            .lessons
            .iter()
            .find(|option| option.id == lesson)?
            .clone();
        Some(DialogueSource {
            catalog_version: self.catalog_version.clone(),
            observation: observation.into(),
            lesson,
        })
    }
}

impl State {
    pub fn dialogue_context(&self) -> DialogueContext {
        let observed = self.rival_observation();
        let mut facts = vec![
            format!(
                "We have completed {} duels together.",
                self.memory.encounters
            ),
            format!("You have won {} duels.", self.memory.player_wins),
        ];
        if let Some(arc) = observed.player_weak_arc {
            facts.push(format!("Your weakest facing circle arc is {arc}."));
            facts.push(format!(
                "You have {} visible diameter braces.",
                self.player
                    .defense
                    .as_ref()
                    .expect("observed circle")
                    .braces
                    .len()
            ));
        } else {
            facts.push("You have no active circle.".into());
        }
        facts.push(format!(
            "You have {} visible scouts.",
            observed.visible_player_scouts
        ));
        if let Some(arc) = self
            .player
            .defense
            .as_ref()
            .and_then(|defense| defense.arcs.iter().position(|arc| arc.damage > 0.0))
        {
            facts.push(format!("Damage is visible on your circle at arc {arc}."));
        }
        if let Some(arc) = self.memory.last_breached_arc {
            facts.push(format!("The last observed breach was at arc {arc}."));
        } else if self.memory.encounters > 0 {
            facts.push("Our last completed duel ended by concession.".into());
        }
        facts.push(
            match self.phase {
                Phase::Preparing => "This duel is in preparation.",
                Phase::Dueling => "This duel is underway.",
                Phase::Won => "You won this duel.",
                Phase::Lost => "You lost this duel.",
            }
            .into(),
        );
        if self.paused {
            facts.push("The duel is paused for discussion.".into());
        }

        let mut lessons = Vec::new();
        let mut add = |id, guidance: &str| {
            lessons.push(LessonOption {
                id,
                guidance: guidance.into(),
            })
        };
        if self.phase == Phase::Preparing && self.player.defense.is_none() {
            add(
                LessonId::DrawCircle,
                "Draw a closed circle around the near marker before beginning a duel. Drawing quality affects local resistance; no snapping makes an imperfect circle perfect.",
            );
        }
        if matches!(self.phase, Phase::Preparing | Phase::Dueling)
            && let Some(defense) = &self.player.defense
        {
            if self.phase == Phase::Preparing {
                add(
                    LessonId::StartDuel,
                    "Begin the duel when your circle is ready. The training rules shown before combat remain pinned for that encounter.",
                );
            } else {
                add(
                    LessonId::AimWave,
                    "Use a valid round or saw wave stroke aimed from your circle toward the rival's circle. Damage affects the struck arc; a straight line is not a wave.",
                );
            }
            if defense
                .arcs
                .iter()
                .any(|arc| arc.damage > 0.0 && arc.material < 3.0)
            {
                add(
                    LessonId::RepairLocalArc,
                    "Trace a damaged arc in Repair mode to deposit more material there, up to three coats. Repair costs chalk and retains accumulated damage; it does not reset the entire circle.",
                );
            }
            if self.can_use_tool(Tool::Brace) {
                add(
                    LessonId::DiameterBracing,
                    "Draw a straight diameter through your circle's center to support arcs at its two endpoints. A brace does not protect every arc, reflect waves, or directly counter scouts.",
                );
            }
            if observed.visible_player_scouts < MAX_CHALKLINGS_PER_ACTOR {
                add(
                    LessonId::MakeScout,
                    if self.binding_pattern.is_some() {
                        "Draw a small closed scout outline near your circle. It attacks until held or bound with a separate tether; a guide diameter is not a physical brace."
                    } else {
                        "Draw a small closed scout outline near your circle, away from brace endpoints, to create an attacking scout. It moves toward the rival and repeatedly bites a local arc; it is not a wave."
                    },
                );
                if defense.braces.iter().flatten().any(|point| {
                    let arc = defense.arc_at(*point);
                    !self.chalklings.iter().any(|scout| scout.owner == Actor::Player
                        && matches!(scout.mode, ScoutMode::Bound { arc: bound, .. } if bound == arc))
                }) {
                    add(
                        LessonId::BindGuard,
                        "A scout drawn near an unoccupied diameter endpoint binds as a guard. The scout's body intercepts waves and fights enemy scouts; the brace itself does not block scouts.",
                    );
                }
            }
            if let Some(layout) = &defense.binding
                && layout.links.len() < layout.pattern.count()
                && self.chalklings.iter().any(|scout| {
                    scout.owner == Actor::Player && !matches!(scout.mode, ScoutMode::Bound { .. })
                })
            {
                add(
                    LessonId::BindSourceGuard,
                    "Tether a legal circle bind point to an unbound scout's current outline. First accepted tether fixes rotation; guide diameters are not drawn. Off-point contacts halve local capacity; repair retains the junction flaw.",
                );
            }
        }
        if matches!(self.phase, Phase::Won | Phase::Lost) {
            add(
                LessonId::Rematch,
                "Rematch starts a new preparation phase and keeps learned techniques and encounter memory. Training chalk can be refilled outside combat.",
            );
            if self.memory.last_breached_arc.is_some() {
                add(
                    LessonId::ReviewBreach,
                    if self.binding_pattern.is_some() {
                        "Use before/after breach review to inspect the decisive local integrity change. A bad tether junction can cause a breach by reducing capacity below existing damage. A breach does not mean all vitality was lost."
                    } else {
                        "Use the before-hit and after-breach review controls to inspect the decisive local impact. One breached arc ends this training duel; it does not mean all vitality was lost."
                    },
                );
            }
        }
        if self.phase != Phase::Dueling
            && self.apprenticeship.as_ref().is_some_and(|progress| {
                progress.diameter_bracing.is_none() && progress.available_breach.is_some()
            })
        {
            add(
                LessonId::StudyBreach,
                if self.binding_pattern.is_some() {
                    "Study the recorded breach to unlock the separate diameter-brace training technique. It does not add physical guide reinforcement to a binding circle. Only the accepted Study action grants the technique."
                } else {
                    "Use the Study breach button to learn diameter bracing from the recorded outcome. A win or loss breach qualifies; concession does not. Only the accepted Study action grants the technique, not Sera's words."
                },
            );
        }
        if let Some(pattern) = self.binding_pattern {
            facts.push(format!("Your selected circle uses {} equally spaced bind points. Its first accepted tether fixes their rotation.",pattern.count()));
            if let Some(layout) = self
                .player
                .defense
                .as_ref()
                .and_then(|d| d.binding.as_ref())
            {
                facts.push(if layout.axis.is_some() {
                    format!(
                        "Your circle's binding rotation is fixed, with {} active guard tethers.",
                        layout.links.len()
                    )
                } else {
                    "Your circle's binding rotation is not fixed yet; no tether has been accepted."
                        .into()
                });
                let weakened = self
                    .player
                    .defense
                    .as_ref()
                    .expect("layout has a circle")
                    .arcs
                    .iter()
                    .filter(|a| a.weak_junction)
                    .count();
                if weakened > 0 {
                    facts.push(format!("Your circle has {weakened} off-point tether junction arcs. Their capacity is halved; repair retains these geometric flaws."));
                }
            }
        }
        DialogueContext {
            catalog_version: if self.binding_pattern.is_some() {
                BINDING_LESSON_CATALOG_VERSION
            } else {
                LESSON_CATALOG_VERSION
            }
            .into(),
            facts,
            lessons,
            review_invariants: Vec::new(),
        }
    }

    pub fn reviewed_dialogue_context(&self) -> DialogueContext {
        self.dialogue_context().with_review_rules()
    }
}

impl DialogueContext {
    pub fn with_review_rules(self) -> Self {
        let mut context = self;
        let binding = [
            BINDING_LESSON_CATALOG_VERSION,
            BINDING_REVIEW_CATALOG_VERSION,
        ]
        .contains(&context.catalog_version.as_str());
        context.catalog_version = if binding {
            BINDING_REVIEW_CATALOG_VERSION
        } else {
            REVIEWED_LESSON_CATALOG_VERSION
        }
        .into();
        context.review_invariants = [
            "Circles are drawn freehand. There is no perfect-circle snapping. Imperfect geometry retains its local flaws.",
            "A diameter brace supports endpoint arcs. It does not reflect waves, block scouts or protect every arc.",
            "Scout bodies can intercept waves and fight opposing scouts whether bound, held or moving. A guard is a bound scout, not a brace.",
            "The player's weak arc belongs to the human's circle. Attacking the rival requires aiming at the rival's circle. A past breach does not establish the rival's current weak arc.",
            "ReviewBreach means using before/after impact review controls. StudyBreach means the separate Study action that unlocks a technique from a qualifying recorded breach. Sera's words cannot grant rewards.",
            "Only the supplied facts establish history. Advice may be encouraging and original, but must clearly express its selected lesson without adding abilities, injuries, hidden supplies or promises.",
        ].into_iter().map(str::to_owned).collect();
        if binding {
            context.review_invariants[1] = "This circle uses implicit 2/4/6-point bindings; no physical diameter brace is available. A valid tether binds a scout without adding circle support. Off-point tether junctions halve local capacity and retain damage; repair adds material without erasing the flaw.".into();
            context.review_invariants[4] = "ReviewBreach means using before/after integrity review controls, including junction capacity loss without an incoming impact. StudyBreach means the separate Study action that unlocks a technique from a qualifying recorded breach. Sera's words cannot grant rewards.".into();
        }
        context
    }
}

/// A retrieved view of the pinned catalogue, not a second rules catalogue.
/// Keeps all invariants so an off-topic claim cannot escape review by lesson selection.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FocusedReviewSources {
    pub catalog_version: String,
    pub accepted_facts: Vec<String>,
    pub selected_lesson: LessonOption,
    pub invariants: Vec<String>,
    pub human_defensive_weak_arc: Option<usize>,
    pub previous_breach_arc: Option<usize>,
    pub current_rival_weak_arc: Option<usize>,
}

impl DialogueContext {
    pub fn focused_review_sources(
        &self,
        proposal: &crate::ai::DialogueProposal,
        observation: &RivalObservation,
    ) -> Option<FocusedReviewSources> {
        if ![
            REVIEWED_LESSON_CATALOG_VERSION,
            BINDING_REVIEW_CATALOG_VERSION,
        ]
        .contains(&self.catalog_version.as_str())
        {
            return None;
        }
        let source = self.source(&proposal.observation, proposal.lesson)?;
        Some(FocusedReviewSources {
            catalog_version: self.catalog_version.clone(),
            accepted_facts: self.facts.clone(),
            selected_lesson: source.lesson,
            invariants: self.review_invariants.clone(),
            human_defensive_weak_arc: observation.player_weak_arc,
            previous_breach_arc: observation.memory.last_breached_arc,
            // The rival's current weak arc is deliberately absent from this observation.
            current_rival_weak_arc: None,
        })
    }
}

/// Explicit speech ownership for the opt-in v10/v4 experiment, outside old catalogues.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct DialoguePerspective {
    pub speaker: Actor,
    pub speaker_name: &'static str,
    pub addressee: Actor,
    pub first_person: Actor,
    pub second_person: Actor,
}

impl DialoguePerspective {
    pub fn sera_to_player() -> Self {
        Self {
            speaker: Actor::Rival,
            speaker_name: "Sera",
            addressee: Actor::Player,
            first_person: Actor::Rival,
            second_person: Actor::Player,
        }
    }
}
