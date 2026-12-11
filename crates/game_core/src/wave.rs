//! Freehand wave recognition for the explicitly adapted demo ruleset.
use crate::{Vec2, geometry::valid_points};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum WaveKind {
    Round,
    Saw,
}

#[derive(Clone, Debug, Error, PartialEq)]
pub enum WaveError {
    #[error("Draw a forward wave with alternating crests and troughs, at least 0.12 m long.")]
    NotWave,
    #[error(
        "The drawn wave does not match this tool: round curves or angular saw crests are required."
    )]
    WrongProfile,
}

#[derive(Clone, Debug)]
pub struct WaveStroke {
    pub direction: Vec2,
    pub amplitude: f32,
    pub slope_flatness: f32,
}

impl WaveStroke {
    pub fn analyze(points: &[Vec2], kind: WaveKind) -> Result<Self, WaveError> {
        if !valid_points(points) || points.len() < 8 {
            return Err(WaveError::NotWave);
        }
        let chord = *points.last().unwrap() - points[0];
        let length = chord.length();
        if !(0.12..=2.5).contains(&length) {
            return Err(WaveError::NotWave);
        }
        let direction = chord / length;
        let normal = Vec2::new(-direction.y, direction.x);
        let mut projected: Vec<Vec2> = Vec::new();
        for point in points {
            let relative = *point - points[0];
            let p = Vec2::new(relative.dot(direction), relative.dot(normal));
            if p.x < -length * 0.02 || p.x > length * 1.02 {
                return Err(WaveError::NotWave);
            }
            if let Some(previous) = projected.last() {
                if p.x < previous.x - length * 0.015 {
                    return Err(WaveError::NotWave);
                }
                if p.x <= previous.x + 1e-6 {
                    continue;
                }
            }
            projected.push(p);
        }
        if projected.len() < 8 {
            return Err(WaveError::NotWave);
        }
        // Resample along the direction of travel: speed/sample density must not
        // turn a smooth profile into a sharp one, or change the inferred amplitude.
        let mut lateral = Vec::with_capacity(97);
        let mut edge = 0;
        for i in 0..=96 {
            let x = length * i as f32 / 96.0;
            while edge + 2 < projected.len() && projected[edge + 1].x < x {
                edge += 1;
            }
            let a = projected[edge];
            let b = projected[edge + 1];
            let t = ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0);
            lateral.push(a.y + (b.y - a.y) * t);
        }
        let low = lateral.iter().copied().fold(f32::INFINITY, f32::min);
        let high = lateral.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let amplitude = (high - low) * 0.5;
        if !(0.005..=0.15).contains(&amplitude) || amplitude / length > 0.5 {
            return Err(WaveError::NotWave);
        }
        let middle = (high + low) * 0.5;
        let mut last_sign = 0;
        let mut changes = 0;
        for y in &lateral {
            let sign = if *y > middle + amplitude * 0.2 {
                1
            } else if *y < middle - amplitude * 0.2 {
                -1
            } else {
                0
            };
            if sign != 0 {
                if last_sign != 0 && sign != last_sign {
                    changes += 1;
                }
                last_sign = sign;
            }
        }
        if !(1..=24).contains(&changes) {
            return Err(WaveError::NotWave);
        }
        let mut slopes: Vec<_> = lateral
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .collect();
        let mean = slopes.iter().sum::<f32>() / slopes.len() as f32;
        slopes.sort_by(f32::total_cmp);
        let upper = slopes[slopes.len() * 9 / 10];
        if upper < 1e-5 {
            return Err(WaveError::NotWave);
        }
        let slope_flatness = mean / upper;
        // Triangle/saw profiles have nearly constant slope between corners; round
        // curves continuously vary their slope. This threshold is a demo adaptation.
        let inferred = if slope_flatness >= 0.82 {
            WaveKind::Saw
        } else {
            WaveKind::Round
        };
        if inferred != kind {
            return Err(WaveError::WrongProfile);
        }
        Ok(Self {
            direction,
            amplitude,
            slope_flatness,
        })
    }
}

/// Original synthetic two-period stroke, used by tests and development replays.
pub fn wave_fixture(from: Vec2, toward: Vec2, kind: WaveKind) -> Vec<Vec2> {
    let direction = (toward - from).normalize_or_zero();
    let normal = Vec2::new(-direction.y, direction.x);
    (0..=64)
        .map(|i| {
            let t = i as f32 / 64.0;
            let phase = t * 2.0;
            let y = match kind {
                WaveKind::Round => (phase * std::f32::consts::TAU).sin(),
                WaveKind::Saw => 1.0 - 4.0 * (phase.fract() - 0.5).abs(),
            };
            from + direction * (t * 0.4) + normal * (y * 0.03)
        })
        .collect()
}
