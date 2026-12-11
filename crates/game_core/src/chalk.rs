//! Versioned training supplies. This closed catalogue grants no arbitrary buff payloads.
use crate::simulation::{INITIAL_CHALK, Phase, State};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ChalkFormulation {
    OrdinaryV1,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrainingSupply {
    Ample,
    Standard,
    Focused,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TrainingLoadout {
    pub formulation: ChalkFormulation,
    pub supply: TrainingSupply,
}

impl TrainingLoadout {
    pub const PRESETS: [Self; 3] = [
        Self {
            formulation: ChalkFormulation::OrdinaryV1,
            supply: TrainingSupply::Ample,
        },
        Self {
            formulation: ChalkFormulation::OrdinaryV1,
            supply: TrainingSupply::Standard,
        },
        Self {
            formulation: ChalkFormulation::OrdinaryV1,
            supply: TrainingSupply::Focused,
        },
    ];

    pub fn chalk_units(self) -> u32 {
        match self.supply {
            TrainingSupply::Ample => INITIAL_CHALK,
            TrainingSupply::Standard => 10_000,
            TrainingSupply::Focused => 5_000,
        }
    }

    pub fn label(self) -> &'static str {
        match self.supply {
            TrainingSupply::Ample => "Ordinary chalk · ample 20 m",
            TrainingSupply::Standard => "Ordinary chalk · standard 10 m",
            TrainingSupply::Focused => "Ordinary chalk · focused 5 m",
        }
    }
}

impl State {
    pub fn training_chalk_capacity(&self) -> u32 {
        self.training_loadout
            .map_or(INITIAL_CHALK, TrainingLoadout::chalk_units)
    }

    pub fn can_select_loadout(&self) -> bool {
        self.phase == Phase::Preparing
            && self.pending_stroke.is_none()
            && self.player.defense.is_none()
            && self.chalklings.is_empty()
            && self.last_stroke.is_empty()
    }
}
