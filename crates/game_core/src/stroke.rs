//! Bounded, paid deposition. Chunk boundaries do not change the price of a polyline.
use crate::{Vec2, geometry::valid_points, simulation::Tool};
use serde::{Deserialize, Serialize};

pub const MAX_CHUNK_POINTS: usize = 64;
pub const MAX_STROKE_POINTS: usize = 4096;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PendingStroke {
    pub id: u64,
    pub tool: Tool,
    pub next_chunk: u32,
    pub points: Vec<Vec2>,
    pub length_nm: u64,
    pub charged: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum StrokeEnd {
    Completed,
    Cancelled,
    Exhausted,
    PointLimit,
    Interrupted,
}

pub(crate) struct Deposition {
    pub points: Vec<Vec2>,
    pub length_nm: u64,
    pub charged: u32,
    pub exhausted: bool,
}

impl PendingStroke {
    pub(crate) fn new(id: u64, tool: Tool) -> Self {
        Self {
            id,
            tool,
            next_chunk: 0,
            points: Vec::new(),
            length_nm: 0,
            charged: 0,
        }
    }

    pub(crate) fn accepts(&self, points: &[Vec2]) -> bool {
        points.len() <= MAX_CHUNK_POINTS
            && self.points.len() + points.len() <= MAX_STROKE_POINTS
            && (points.is_empty() || valid_points(points))
    }

    pub(crate) fn deposit(&self, points: &[Vec2], chalk: u32) -> Deposition {
        let mut result = Deposition {
            points: Vec::with_capacity(points.len()),
            length_nm: self.length_nm,
            charged: self.charged,
            exhausted: false,
        };
        let mut previous = self.points.last().copied();
        let affordable_nm = (u64::from(self.charged) + u64::from(chalk)) * 1_000_000;
        for &point in points {
            if let Some(from) = previous {
                // Per-segment nanometers keep the durable accumulator exact across JSON
                // replay and chunk partitions; inventory is still charged in whole millimeters.
                let length_nm = (from.as_dvec2().distance(point.as_dvec2()) * 1e9).round() as u64;
                if result.length_nm + length_nm > affordable_nm {
                    let remaining = affordable_nm.saturating_sub(result.length_nm);
                    if remaining > 0 && length_nm > 0 {
                        let endpoint = from
                            .as_dvec2()
                            .lerp(point.as_dvec2(), remaining as f64 / length_nm as f64)
                            .as_vec2();
                        result.points.push(endpoint);
                    }
                    result.length_nm = affordable_nm;
                    result.charged = self.charged + chalk;
                    result.exhausted = true;
                    return result;
                }
                result.length_nm += length_nm;
            }
            result.points.push(point);
            previous = Some(point);
        }
        result.charged = result.length_nm.div_ceil(1_000_000) as u32;
        result
    }
}
