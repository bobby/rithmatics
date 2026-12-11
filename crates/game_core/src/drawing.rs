use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// A frozen logical drawing plane. Native anchor handles remain in the adapter.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Surface {
    pub id: u64,
    pub revision: u64,
    pub origin: Vec3,
    pub u: Vec3,
    pub v: Vec3,
}

impl Surface {
    pub fn tabletop() -> Self {
        Self {
            id: 1,
            revision: 1,
            origin: Vec3::ZERO,
            u: Vec3::X,
            v: -Vec3::Z,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.origin.is_finite()
            && self.u.is_finite()
            && self.v.is_finite()
            && (self.u.length_squared() - 1.0).abs() < 0.001
            && (self.v.length_squared() - 1.0).abs() < 0.001
            && self.u.dot(self.v).abs() < 0.001
    }

    pub fn project(&self, position: Vec3) -> Option<(Vec2, f32)> {
        if !self.is_valid() || !position.is_finite() {
            return None;
        }
        let relative = position - self.origin;
        Some((
            Vec2::new(relative.dot(self.u), relative.dot(self.v)),
            relative.dot(self.u.cross(self.v)),
        ))
    }

    pub fn unproject(&self, point: Vec2) -> Vec3 {
        self.origin + self.u * point.x + self.v * point.y
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct FingerSample {
    pub time_us: u64,
    pub frame_id: u64,
    pub position: Vec3,
    pub tracked: bool,
    pub engaged: bool,
}

#[derive(Debug, PartialEq)]
pub enum DrawingUpdate {
    Ignored,
    Point { point: Vec2, begins_stroke: bool },
    Lifted,
    Interrupted,
}

/// Spatial deadband, rather than circle snapping. Dropouts and frame changes lift chalk.
#[derive(Default)]
pub struct FingerDrawing {
    last_sample: Option<(u64, u64)>,
    last_point: Option<Vec2>,
    last_surface: Option<(u64, u64)>,
}

impl FingerDrawing {
    pub fn lift(&mut self) -> DrawingUpdate {
        if self.last_point.take().is_some() {
            DrawingUpdate::Lifted
        } else {
            DrawingUpdate::Ignored
        }
    }

    fn interrupt(&mut self) -> DrawingUpdate {
        match self.lift() {
            DrawingUpdate::Lifted => DrawingUpdate::Interrupted,
            other => other,
        }
    }

    pub fn sample(&mut self, sample: FingerSample, surface: Surface) -> DrawingUpdate {
        if let Some((time, frame)) = self.last_sample {
            if sample.time_us <= time {
                return DrawingUpdate::Ignored;
            }
            if frame != sample.frame_id || sample.time_us - time > 150_000 {
                self.last_sample = Some((sample.time_us, sample.frame_id));
                self.last_surface = Some((surface.id, surface.revision));
                return self.interrupt();
            }
        }
        self.last_sample = Some((sample.time_us, sample.frame_id));
        if self
            .last_surface
            .replace((surface.id, surface.revision))
            .is_some_and(|previous| previous != (surface.id, surface.revision))
        {
            return self.interrupt();
        }
        let Some((point, distance)) = surface.project(sample.position) else {
            return self.interrupt();
        };
        let band = if self.last_point.is_some() {
            0.035
        } else {
            0.02
        };
        if !sample.tracked {
            return self.interrupt();
        }
        if !sample.engaged || distance.abs() > band {
            return self.lift();
        }
        if self
            .last_point
            .is_some_and(|last| last.distance(point) > 0.15)
        {
            return self.interrupt();
        }
        if self
            .last_point
            .is_some_and(|last| last.distance(point) < 0.0015)
        {
            return DrawingUpdate::Ignored;
        }
        let begins_stroke = self.last_point.is_none();
        self.last_point = Some(point);
        DrawingUpdate::Point {
            point,
            begins_stroke,
        }
    }
}
