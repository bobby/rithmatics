use glam::Vec2;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const ARC_COUNT: usize = 48;
pub const MIN_RADIUS: f32 = 0.08;
pub const MAX_RADIUS: f32 = 1.25;

#[derive(Clone, Debug, Error, PartialEq)]
pub enum GeometryError {
    #[error("Draw at least twelve distinct points around a circle.")]
    TooShort,
    #[error("Circle boundary crosses, touches or retraces itself. Draw one simple closed loop.")]
    SelfIntersection,
    #[error("Stroke contains invalid or out-of-arena coordinates.")]
    InvalidPoint,
    #[error("The stroke is not a closed, single-turn circle.")]
    NotClosed,
    #[error("Circle size or curvature falls outside this training ruleset.")]
    NotCircular,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArcIntegrity {
    pub quality: f32,
    pub material: f32,
    pub support: f32,
    pub damage: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub weak_junction: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curvature_per_m: Option<f32>,
}

impl ArcIntegrity {
    pub fn capacity(&self) -> f32 {
        let capacity = (3.0 + 9.0 * self.quality) * self.material + self.support;
        if self.weak_junction {
            capacity * 0.5
        } else {
            capacity
        }
    }
    pub fn remaining(&self) -> f32 {
        (self.capacity() - self.damage).max(0.0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Defense {
    pub stroke: Vec<Vec2>,
    pub center: Vec2,
    pub radius: f32,
    pub arcs: Vec<ArcIntegrity>,
    pub braces: Vec<[Vec2; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<crate::binding::BindingLayout>,
}

pub fn stroke_length(points: &[Vec2]) -> f32 {
    points.windows(2).map(|p| p[0].distance(p[1])).sum()
}

pub fn valid_points(points: &[Vec2]) -> bool {
    !points.is_empty()
        && points.len() <= 4096
        && points
            .iter()
            .all(|p| p.is_finite() && p.abs().max_element() <= 4.0)
}

fn resample(points: &[Vec2], count: usize) -> Vec<Vec2> {
    let total = stroke_length(points);
    if total <= f32::EPSILON {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(count);
    let mut segment = 0;
    let mut before = 0.0;
    for index in 0..count {
        let distance = total * index as f32 / (count - 1) as f32;
        while segment + 2 < points.len()
            && before + points[segment].distance(points[segment + 1]) < distance
        {
            before += points[segment].distance(points[segment + 1]);
            segment += 1;
        }
        let length = points[segment].distance(points[segment + 1]);
        let t = if length > 0.0 {
            ((distance - before) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        result.push(points[segment].lerp(points[segment + 1], t));
    }
    result
}

impl Defense {
    pub fn analyze(points: &[Vec2]) -> Result<Self, GeometryError> {
        if !valid_points(points) {
            return Err(GeometryError::InvalidPoint);
        }
        if points.len() < 12 || stroke_length(points) < 0.4 {
            return Err(GeometryError::TooShort);
        }
        let samples = resample(points, 192);
        // Algebraic least-squares circle fit, centered for numerical stability.
        let mean = samples.iter().copied().sum::<Vec2>() / samples.len() as f32;
        let mut xx = 0.0;
        let mut xy = 0.0;
        let mut yy = 0.0;
        let mut xb = 0.0;
        let mut yb = 0.0;
        for p in &samples {
            let p = *p - mean;
            let b = p.length_squared() * 0.5;
            xx += p.x * p.x;
            xy += p.x * p.y;
            yy += p.y * p.y;
            xb += p.x * b;
            yb += p.y * b;
        }
        let determinant = xx * yy - xy * xy;
        if determinant.abs() < 1e-7 {
            return Err(GeometryError::NotCircular);
        }
        let center = mean
            + Vec2::new(
                (xb * yy - yb * xy) / determinant,
                (yb * xx - xb * xy) / determinant,
            );
        let radius = samples.iter().map(|p| p.distance(center)).sum::<f32>() / samples.len() as f32;
        if !(MIN_RADIUS..=MAX_RADIUS).contains(&radius) {
            return Err(GeometryError::NotCircular);
        }
        if points[0].distance(*points.last().unwrap()) > (radius * 0.12).max(0.012) {
            return Err(GeometryError::NotClosed);
        }
        let mut turn = 0.0_f32;
        let mut travel = 0.0_f32;
        for pair in samples.windows(2) {
            let a = pair[0] - center;
            let b = pair[1] - center;
            let angle = a.perp_dot(b).atan2(a.dot(b));
            turn += angle;
            travel += angle.abs();
        }
        if (turn.abs() - std::f32::consts::TAU).abs() > 0.35 || travel > 7.2 {
            return Err(GeometryError::NotClosed);
        }
        let mut errors = [0.0_f32; ARC_COUNT];
        let mut counts = [0_u32; ARC_COUNT];
        for p in &samples {
            let relative = *p - center;
            let index = angle_index(relative);
            errors[index] += (relative.length() - radius).abs() / radius;
            counts[index] += 1;
        }
        if counts.contains(&0) {
            return Err(GeometryError::NotClosed);
        }
        let arcs: Vec<_> = (0..ARC_COUNT)
            .map(|index| {
                let error = errors[index] / counts[index] as f32;
                ArcIntegrity {
                    quality: (1.0 - error * 5.0).clamp(0.05, 1.0),
                    material: 1.0,
                    support: 0.0,
                    damage: 0.0,
                    weak_junction: false,
                    curvature_per_m: None,
                }
            })
            .collect();
        if arcs.iter().map(|a| a.quality).sum::<f32>() / (ARC_COUNT as f32) < 0.35 {
            return Err(GeometryError::NotCircular);
        }
        Ok(Self {
            stroke: points.to_vec(),
            center,
            radius,
            arcs,
            braces: Vec::new(),
            binding: None,
        })
    }

    /// New-input adaptation. Legacy `analyze` remains pinned for recorded Circle strokes.
    pub fn analyze_simple_v1(points: &[Vec2]) -> Result<Self, GeometryError> {
        let defense = Self::analyze(points)?;
        if !simple_boundary(points, defense.radius) {
            return Err(GeometryError::SelfIntersection);
        }
        Ok(defense)
    }

    pub fn arc_at(&self, point: Vec2) -> usize {
        if self.binding.is_some() {
            let relative = point - self.center;
            let scaled = relative
                .y
                .atan2(relative.x)
                .rem_euclid(std::f32::consts::TAU)
                / std::f32::consts::TAU
                * ARC_COUNT as f32;
            // Source-binding V1 tie rule: tiny root/endpoint rounding differences must
            // not turn one contact into flaws in two adjacent arcs. No point is moved.
            let nearest = scaled.round();
            return if (scaled - nearest).abs() <= 0.001 {
                nearest as usize % ARC_COUNT
            } else {
                scaled as usize
            };
        }
        angle_index(point - self.center)
    }

    /// Source-binding V1 diagnostic. Finite-window curvature is not a new strength formula.
    /// Missing endpoint coverage stays absent rather than inventing a closure segment.
    pub fn measure_curvature_v1(&mut self) {
        let samples = resample(&self.stroke, 192);
        let mut sums = [0.0_f64; ARC_COUNT];
        let mut counts = [0_u32; ARC_COUNT];
        for window in samples.windows(9) {
            let a = window[0].as_dvec2();
            let b = window[4].as_dvec2();
            let c = window[8].as_dvec2();
            let ab = b - a;
            let bc = c - b;
            let ac = c - a;
            let denominator = ab.length() * bc.length() * ac.length();
            if denominator > 1e-12 {
                let k = 2.0 * ab.perp_dot(ac).abs() / denominator;
                if k.is_finite() {
                    let arc = self.arc_at(window[4]);
                    sums[arc] += k;
                    counts[arc] += 1;
                }
            }
        }
        for (i, arc) in self.arcs.iter_mut().enumerate() {
            arc.curvature_per_m = (counts[i] > 0).then(|| (sums[i] / counts[i] as f64) as f32);
        }
    }
    pub fn weakest_arc(&self) -> usize {
        self.arcs
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.remaining().total_cmp(&b.1.remaining()))
            .map_or(0, |(i, _)| i)
    }
    pub fn point_on_arc(&self, index: usize) -> Vec2 {
        let angle = (index as f32 + 0.5) * std::f32::consts::TAU / ARC_COUNT as f32;
        self.center + Vec2::new(angle.cos(), angle.sin()) * self.radius
    }
    pub fn hit(&mut self, index: usize, damage: f32) -> bool {
        if index >= self.arcs.len() || !damage.is_finite() || damage <= 0.0 {
            return false;
        }
        self.arcs[index].damage += damage;
        self.arcs[index].remaining() <= 0.0
    }
    pub fn repair(&mut self, index: usize, material: f32) {
        if index < self.arcs.len() && material.is_finite() && material > 0.0 {
            self.arcs[index].material = (self.arcs[index].material + material).min(3.0);
        }
    }

    /// Split each deposited segment at the repair annulus and arc boundaries.
    /// Only in-band length contributes, independently of input sample density.
    pub fn repair_lengths(&self, points: &[Vec2]) -> Vec<(usize, f32)> {
        if !valid_points(points) {
            return Vec::new();
        }
        let band = 0.045_f64;
        let radius = self.radius as f64;
        let boundaries: Vec<_> = (0..ARC_COUNT)
            .map(|i| {
                let angle = i as f64 * std::f64::consts::TAU / ARC_COUNT as f64;
                glam::DVec2::new(angle.cos(), angle.sin())
            })
            .collect();
        let mut lengths = std::collections::BTreeMap::<usize, f64>::new();
        for pair in points.windows(2) {
            let from = (pair[0] - self.center).as_dvec2();
            let delta = (pair[1] - pair[0]).as_dvec2();
            let squared = delta.length_squared();
            if squared <= 1e-16 {
                continue;
            }
            let mut cuts = vec![0.0_f64, 1.0];
            let linear = 2.0 * from.dot(delta);
            for edge_radius in [(radius - band).max(0.0), radius + band] {
                let constant = from.length_squared() - edge_radius * edge_radius;
                let discriminant = linear * linear - 4.0 * squared * constant;
                if discriminant >= 0.0 {
                    for cut in [
                        (-linear - discriminant.sqrt()) / (2.0 * squared),
                        (-linear + discriminant.sqrt()) / (2.0 * squared),
                    ] {
                        if cut > 0.0 && cut < 1.0 {
                            cuts.push(cut);
                        }
                    }
                }
            }
            for boundary in &boundaries {
                let denominator = delta.perp_dot(*boundary);
                if denominator.abs() <= 1e-12 {
                    continue;
                }
                let cut = -from.perp_dot(*boundary) / denominator;
                if cut > 0.0 && cut < 1.0 && (from + delta * cut).dot(*boundary) >= 0.0 {
                    cuts.push(cut);
                }
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-10);
            for interval in cuts.windows(2) {
                let relative = from + delta * ((interval[0] + interval[1]) * 0.5);
                if (relative.length() - radius).abs() <= band {
                    let arc = angle_index(relative.as_vec2());
                    *lengths.entry(arc).or_default() +=
                        squared.sqrt() * (interval[1] - interval[0]);
                }
            }
        }
        lengths
            .into_iter()
            .map(|(arc, length)| (arc, length as f32))
            .collect()
    }

    /// Demo adaptation: a straight diameter braces its two endpoints. Not a canon binding rule.
    pub fn brace(&mut self, points: &[Vec2]) -> bool {
        if self.binding.is_some() {
            return false;
        }
        if points.len() < 2 || !valid_points(points) {
            return false;
        }
        let a = points[0];
        let b = *points.last().unwrap();
        let distance = a.distance(b);
        if distance < self.radius * 1.8
            || (a.distance(self.center) - self.radius).abs() > self.radius * 0.12
            || (b.distance(self.center) - self.radius).abs() > self.radius * 0.12
            || ((a + b) * 0.5).distance(self.center) > self.radius * 0.12
            || points
                .iter()
                .any(|p| ((*p - a).perp_dot(b - a)).abs() / distance > self.radius * 0.08)
        {
            return false;
        }
        for point in [a, b] {
            let index = self.arc_at(point);
            for offset in [ARC_COUNT - 1, 0, 1] {
                let arc = &mut self.arcs[(index + offset) % ARC_COUNT];
                arc.support = (arc.support + 2.0).min(4.0);
            }
        }
        self.braces.push([a, b]);
        true
    }
}

fn angle_index(relative: Vec2) -> usize {
    ((relative
        .y
        .atan2(relative.x)
        .rem_euclid(std::f32::consts::TAU)
        / std::f32::consts::TAU
        * ARC_COUNT as f32) as usize)
        .min(ARC_COUNT - 1)
}

pub fn circle_fixture(center: Vec2, radius: f32, dent: f32) -> Vec<Vec2> {
    (0..=192)
        .map(|i| {
            let t = i as f32 / 192.0 * std::f32::consts::TAU;
            let r = radius * (1.0 - dent * (t.cos().max(0.0)).powi(16));
            center + Vec2::new(t.cos(), t.sin()) * r
        })
        .collect()
}

/// Topology uses the original deposited polyline, not the fit's 192 resampled points.
/// AABB sweep prunes disjoint edges; the 4,096-point input bound caps worst-case work.
fn simple_boundary(points: &[Vec2], radius: f32) -> bool {
    let mut vertices: Vec<_> = points.iter().copied().map(Vec2::as_dvec2).collect();
    vertices.dedup();
    // Only normalize radius-relative floating closure noise (at most 12.5 micrometers), not tracking flaws.
    // The raw stroke and quality fit stay unchanged. Other accepted gaps get an explicit closing edge.
    let closure_epsilon = f64::from(radius) * 1e-5;
    let first = vertices[0];
    let last = vertices.last_mut().expect("validated circle has vertices");
    if last.distance(first) <= closure_epsilon {
        *last = first;
    } else {
        vertices.push(first);
    }
    vertices.dedup();
    let edges: Vec<_> = vertices.windows(2).map(|pair| (pair[0], pair[1])).collect();
    for index in 0..edges.len() {
        let before = edges[index].1 - edges[index].0;
        let after = edges[(index + 1) % edges.len()].1 - edges[(index + 1) % edges.len()].0;
        if before.perp_dot(after) == 0.0 && before.dot(after) < 0.0 {
            return false;
        }
    }
    let mut ordered: Vec<_> = (0..edges.len()).collect();
    ordered.sort_by(|&a, &b| {
        edges[a]
            .0
            .x
            .min(edges[a].1.x)
            .total_cmp(&edges[b].0.x.min(edges[b].1.x))
            .then(a.cmp(&b))
    });
    for (offset, &a) in ordered.iter().enumerate() {
        let (from, to) = edges[a];
        for &b in &ordered[offset + 1..] {
            let (other_from, other_to) = edges[b];
            if other_from.x.min(other_to.x) > from.x.max(to.x) {
                break;
            }
            if a.abs_diff(b) == 1 || a.abs_diff(b) == edges.len() - 1 {
                continue;
            }
            if from.y.min(to.y) > other_from.y.max(other_to.y)
                || other_from.y.min(other_to.y) > from.y.max(to.y)
            {
                continue;
            }
            let side = |p: glam::DVec2, q: glam::DVec2, r: glam::DVec2| (q - p).perp_dot(r - p);
            let opposite = |x: f64, y: f64| (x <= 0.0 && y >= 0.0) || (x >= 0.0 && y <= 0.0);
            if opposite(side(from, to, other_from), side(from, to, other_to))
                && opposite(
                    side(other_from, other_to, from),
                    side(other_from, other_to, to),
                )
            {
                return false;
            }
        }
    }
    true
}
