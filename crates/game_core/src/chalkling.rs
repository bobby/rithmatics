//! A small, drawn scout. Binding/strength constants are explicit demo adaptations.
use crate::{
    Vec2,
    geometry::{stroke_length, valid_points},
    simulation::Actor,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MAX_CHALKLINGS_PER_ACTOR: usize = 6;
pub const SCOUT_SPEED: f32 = 0.35;
pub const SCOUT_HEALTH: f32 = 3.0;
pub const BITE_DAMAGE: f32 = 1.5;
pub const BITE_INTERVAL: u64 = 60;
pub const MELEE_INTERVAL: u64 = 30;

#[derive(Clone, Debug, Error, PartialEq)]
pub enum SketchError {
    #[error("Draw a closed scout outline with at least four corners.")]
    Open,
    #[error("Scout outline must be simple, finite, and fit within a 0.3 m footprint.")]
    Invalid,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ScoutSketch {
    pub center: Vec2,
    /// Immutable local outline; generated art cannot change this authoritative footprint.
    pub outline: Vec<Vec2>,
    pub radius: f32,
}

impl ScoutSketch {
    pub fn analyze(points: &[Vec2]) -> Result<Self, SketchError> {
        if !valid_points(points) || points.len() > 256 {
            return Err(SketchError::Invalid);
        }
        if points.len() < 5 || points[0].distance(*points.last().unwrap()) > 0.02 {
            return Err(SketchError::Open);
        }
        let mut polygon = points.to_vec();
        *polygon.last_mut().unwrap() = polygon[0];
        let mut twice_area = 0.0;
        let mut weighted_center = Vec2::ZERO;
        for pair in polygon.windows(2) {
            if pair[0].distance_squared(pair[1]) < 1e-10 {
                return Err(SketchError::Invalid);
            }
            let cross = pair[0].perp_dot(pair[1]);
            twice_area += cross;
            weighted_center += (pair[0] + pair[1]) * cross;
        }
        if !(0.0008..=0.1).contains(&twice_area.abs()) || stroke_length(&polygon) > 1.5 {
            return Err(SketchError::Invalid);
        }
        // Reject self-intersections, including a nonadjacent edge touching or overlapping.
        let edges = polygon.len() - 1;
        for i in 0..edges {
            for j in i + 1..edges {
                if j == i + 1 || (i == 0 && j == edges - 1) {
                    continue;
                }
                if segments_touch(polygon[i], polygon[i + 1], polygon[j], polygon[j + 1]) {
                    return Err(SketchError::Invalid);
                }
            }
        }
        let center = weighted_center / (3.0 * twice_area);
        let outline: Vec<_> = polygon.iter().map(|point| *point - center).collect();
        let radius = outline.iter().map(|p| p.length()).fold(0.0_f32, f32::max);
        if !(0.02..=0.15).contains(&radius) || !center.is_finite() {
            return Err(SketchError::Invalid);
        }
        Ok(Self {
            center,
            outline,
            radius,
        })
    }

    pub fn diamond(center: Vec2) -> Self {
        Self::analyze(&[
            center + Vec2::new(0.0, 0.04),
            center + Vec2::new(0.04, 0.0),
            center + Vec2::new(0.0, -0.04),
            center + Vec2::new(-0.04, 0.0),
            center + Vec2::new(0.0, 0.04),
        ])
        .expect("valid built-in scout")
    }
}

fn segments_touch(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let orient = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    let on = |p: Vec2, q: Vec2, r: Vec2| {
        orient(p, q, r).abs() < 1e-7
            && r.cmpge(p.min(q) - Vec2::splat(1e-6)).all()
            && r.cmple(p.max(q) + Vec2::splat(1e-6)).all()
    };
    let (ac, ad, ca, cb) = (
        orient(a, b, c),
        orient(a, b, d),
        orient(c, d, a),
        orient(c, d, b),
    );
    ac * ad < 0.0 && ca * cb < 0.0 || on(a, b, c) || on(a, b, d) || on(c, d, a) || on(c, d, b)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScoutOrder {
    Attack,
    Hold,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ScoutMode {
    Bound {
        position: Vec2,
        arc: usize,
    },
    Held {
        position: Vec2,
    },
    Attacking {
        from: Vec2,
        to: Vec2,
        target_arc: usize,
        start_tick: u64,
        arrival_tick: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Chalkling {
    pub id: u64,
    pub owner: Actor,
    pub outline: Vec<Vec2>,
    pub radius: f32,
    pub health: f32,
    pub mode: ScoutMode,
    pub next_attack_tick: u64,
}

impl Chalkling {
    pub fn position_at(&self, tick: u64) -> Vec2 {
        match self.mode {
            ScoutMode::Bound { position, .. } | ScoutMode::Held { position } => position,
            ScoutMode::Attacking {
                from,
                to,
                start_tick,
                arrival_tick,
                ..
            } => {
                let elapsed = tick.saturating_sub(start_tick) as f32;
                let duration = (arrival_tick - start_tick).max(1) as f32;
                from.lerp(to, (elapsed / duration).clamp(0.0, 1.0))
            }
        }
    }

    pub fn attack_mode(from: Vec2, to: Vec2, target_arc: usize, tick: u64) -> ScoutMode {
        let duration = (from.distance(to) / SCOUT_SPEED * 60.0).ceil().max(1.0) as u64;
        ScoutMode::Attacking {
            from,
            to,
            target_arc,
            start_tick: tick,
            arrival_tick: tick + duration,
        }
    }
}
