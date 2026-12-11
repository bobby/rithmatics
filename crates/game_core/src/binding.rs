//! Source-backed 2/4/6-point topology; numerical recognition bands are demo adaptations.
use crate::{
    Vec2,
    geometry::{Defense, valid_points},
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const RADIAL_TOLERANCE: f32 = 0.02;
pub const ANGULAR_TOLERANCE: f32 = 0.06;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
/// V1's verified uniform layouts only. Nine-point geometry needs a different representation.
pub enum BindingPattern {
    Two,
    Four,
    Six,
}

impl BindingPattern {
    pub const ALL: [Self; 3] = [Self::Two, Self::Four, Self::Six];
    pub fn count(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Four => 4,
            Self::Six => 6,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BindingLink {
    pub scout_id: u64,
    pub node: usize,
    pub arc: usize,
    pub anchor: Vec2,
    pub stroke: Vec<Vec2>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
/// Presence pins source-binding V1 semantics; future balancing must use a new profile/tag.
pub struct BindingLayout {
    pub pattern: BindingPattern,
    /// First accepted tether chooses rotation; never inferred from a circular stroke's start.
    pub axis: Option<Vec2>,
    pub links: Vec<BindingLink>,
}

#[derive(Clone, Debug, Error, PartialEq)]
pub enum BindingError {
    #[error("Start a tether on the circle and end it on a scout's outline.")]
    NoContact,
    #[error("That bind point is occupied. Release or move its guard first.")]
    Occupied,
    #[error("This tether touches the ward away from its bind points; that junction is weakened.")]
    OffPoint { arc: usize },
    #[error("Use one circle attachment per tether; do not cross the ward again.")]
    MultipleContacts,
}

#[derive(Clone, Debug)]
pub struct TetherPlacement {
    pub axis: Vec2,
    pub node: usize,
    pub arc: usize,
    pub anchor: Vec2,
    pub tip: Vec2,
    pub near_cutoff: bool,
}

impl BindingLayout {
    pub fn new(pattern: BindingPattern) -> Self {
        Self {
            pattern,
            axis: None,
            links: Vec::new(),
        }
    }

    pub fn nodes(&self, defense: &Defense) -> Vec<Vec2> {
        self.axis
            .map_or_else(Vec::new, |axis| self.nodes_with_axis(defense, axis))
    }

    /// Every illegal contact in the deposited stroke, deduplicated in stable arc order.
    pub fn illegal_contact_arcs(&self, defense: &Defense, points: &[Vec2]) -> Vec<usize> {
        if !valid_points(points) || points.len() < 2 {
            return Vec::new();
        }
        let radial_error = |p: Vec2| (p.distance(defense.center) - defense.radius).abs();
        let start = if radial_error(points[0]) <= radial_error(*points.last().unwrap()) {
            points[0]
        } else {
            *points.last().unwrap()
        };
        let Some(axis) = self
            .axis
            .or_else(|| (start - defense.center).try_normalize())
        else {
            return Vec::new();
        };
        let nodes = self.nodes_with_axis(defense, axis);
        let mut arcs = Vec::new();
        for contact in tether_contacts(defense, points) {
            let Some(relative) = (contact - defense.center).try_normalize() else {
                continue;
            };
            if !nodes.iter().any(|p| {
                let n = (*p - defense.center) / defense.radius;
                n.perp_dot(relative).atan2(n.dot(relative)).abs() <= ANGULAR_TOLERANCE
            }) {
                let arc = defense.arc_at(contact);
                if !arcs.contains(&arc) {
                    arcs.push(arc);
                }
            }
        }
        arcs.sort_unstable();
        arcs
    }

    fn nodes_with_axis(&self, defense: &Defense, axis: Vec2) -> Vec<Vec2> {
        (0..self.pattern.count())
            .map(|index| {
                let angle = std::f32::consts::TAU * index as f32 / self.pattern.count() as f32;
                let (s, c) = angle.sin_cos();
                defense.center
                    + Vec2::new(axis.x * c - axis.y * s, axis.x * s + axis.y * c) * defense.radius
            })
            .collect()
    }

    pub fn place(
        &self,
        defense: &Defense,
        points: &[Vec2],
    ) -> Result<TetherPlacement, BindingError> {
        if !valid_points(points) || points.len() < 2 {
            return Err(BindingError::NoContact);
        }
        if self.axis.is_some()
            && let Some(arc) = self.illegal_contact_arcs(defense, points).first()
        {
            return Err(BindingError::OffPoint { arc: *arc });
        }
        let radial_error = |point: Vec2| (point.distance(defense.center) - defense.radius).abs();
        let (start, tip) = if radial_error(points[0]) <= radial_error(*points.last().unwrap()) {
            (points[0], *points.last().unwrap())
        } else {
            (*points.last().unwrap(), points[0])
        };
        if radial_error(start) > RADIAL_TOLERANCE {
            return Err(BindingError::NoContact);
        }
        // Unpinned layouts also validate the other endpoint against the proposed rotation.
        if let Some(arc) = self.illegal_contact_arcs(defense, points).first() {
            return Err(BindingError::OffPoint { arc: *arc });
        }
        let direction = (start - defense.center)
            .try_normalize()
            .ok_or(BindingError::NoContact)?;
        let axis = self.axis.unwrap_or(direction);
        let nodes = self.nodes_with_axis(defense, axis);
        let (node, anchor) = nodes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.distance_squared(start)
                    .total_cmp(&b.distance_squared(start))
            })
            .map(|(i, p)| (i, *p))
            .expect("pattern has points");
        let angle = ((anchor - defense.center) / defense.radius)
            .perp_dot(direction)
            .atan2(((anchor - defense.center) / defense.radius).dot(direction))
            .abs();
        if angle > ANGULAR_TOLERANCE {
            return Err(BindingError::OffPoint {
                arc: defense.arc_at(start),
            });
        }
        // Test the deposited polyline, not a rendered/straightened approximation.
        for contact in tether_contacts(defense, points) {
            let relative = (contact - defense.center) / defense.radius;
            let legal = nodes.iter().any(|p| {
                let n = (*p - defense.center) / defense.radius;
                n.perp_dot(relative).atan2(n.dot(relative)).abs() <= ANGULAR_TOLERANCE
            });
            if !legal {
                return Err(BindingError::OffPoint {
                    arc: defense.arc_at(contact),
                });
            }
            if contact.distance(anchor) > defense.radius * ANGULAR_TOLERANCE + RADIAL_TOLERANCE {
                return Err(BindingError::MultipleContacts);
            }
        }
        if self.links.iter().any(|link| link.node == node) {
            return Err(BindingError::Occupied);
        }
        Ok(TetherPlacement {
            axis,
            node,
            arc: defense.arc_at(anchor),
            anchor,
            tip,
            near_cutoff: angle >= ANGULAR_TOLERANCE * 0.8
                || radial_error(start) >= RADIAL_TOLERANCE * 0.8,
        })
    }
}

/// Endpoint tolerance and exact segment intersections must use one contact definition.
fn tether_contacts(defense: &Defense, points: &[Vec2]) -> Vec<Vec2> {
    points
        .first()
        .into_iter()
        .chain(points.last())
        .copied()
        .filter(|p| (p.distance(defense.center) - defense.radius).abs() <= RADIAL_TOLERANCE)
        .chain(
            points
                .windows(2)
                .flat_map(|pair| circle_contacts(pair[0], pair[1], defense.center, defense.radius)),
        )
        .collect()
}

fn circle_contacts(a: Vec2, b: Vec2, center: Vec2, radius: f32) -> Vec<Vec2> {
    let origin = (a - center).as_dvec2();
    let delta = (b - a).as_dvec2();
    let squared = delta.length_squared();
    if squared <= f64::EPSILON {
        return Vec::new();
    }
    let linear = 2.0 * origin.dot(delta);
    let discriminant =
        linear * linear - 4.0 * squared * (origin.length_squared() - (radius as f64).powi(2));
    if discriminant < 0.0 {
        return Vec::new();
    }
    [
        (-linear - discriminant.sqrt()) / (2.0 * squared),
        (-linear + discriminant.sqrt()) / (2.0 * squared),
    ]
    .into_iter()
    .filter(|t| (0.0..=1.0).contains(t))
    .map(|t| a + (b - a) * t as f32)
    .collect()
}

pub fn outline_distance(point: Vec2, position: Vec2, outline: &[Vec2]) -> f32 {
    if !point.is_finite() || !position.is_finite() || outline.iter().any(|p| !p.is_finite()) {
        return f32::INFINITY;
    }
    outline
        .windows(2)
        .map(|edge| {
            let a = position + edge[0];
            let d = edge[1] - edge[0];
            let t = if d.length_squared() > f32::EPSILON {
                ((point - a).dot(d) / d.length_squared()).clamp(0.0, 1.0)
            } else {
                0.0
            };
            point.distance(a + d * t)
        })
        .fold(f32::INFINITY, f32::min)
}
