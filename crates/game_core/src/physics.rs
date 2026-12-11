//! Rapier types are private implementation details, never part of core's public API.
use glam::Vec3;
use rapier3d::prelude::*;

/// Exact sphere/ray query used for volumetric chalkling targeting.
pub fn ray_hits_chalkling(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> bool {
    if !origin.is_finite()
        || !direction.is_finite()
        || !center.is_finite()
        || !radius.is_finite()
        || radius <= 0.0
        || direction.length_squared() < 1e-8
    {
        return false;
    }
    let direction = direction.normalize();
    let ball = Ball::new(radius);
    let ray = Ray::new(
        rapier3d::math::Vector::new(origin.x, origin.y, origin.z),
        rapier3d::math::Vector::new(direction.x, direction.y, direction.z),
    );
    ball.cast_ray(
        &rapier3d::math::Pose::translation(center.x, center.y, center.z),
        &ray,
        20.0,
        true,
    )
    .is_some()
}

/// Swept sphere interception against a moving scout, expressed as fraction of this segment.
/// Relative motion prevents fast waves tunneling between fixed simulation ticks.
pub fn scout_interception(
    wave_from: Vec3,
    wave_to: Vec3,
    scout_from: Vec3,
    scout_to: Vec3,
    radius: f32,
) -> Option<f32> {
    if !wave_from.is_finite()
        || !wave_to.is_finite()
        || !scout_from.is_finite()
        || !scout_to.is_finite()
        || !radius.is_finite()
        || radius <= 0.0
    {
        return None;
    }
    let origin = wave_from - scout_from;
    let displacement = (wave_to - wave_from) - (scout_to - scout_from);
    if origin.length_squared() <= radius * radius {
        return Some(0.0);
    }
    let distance = displacement.length();
    if distance <= 1e-8 {
        return None;
    }
    let direction = displacement / distance;
    let ray = Ray::new(
        rapier3d::math::Vector::new(origin.x, origin.y, origin.z),
        rapier3d::math::Vector::new(direction.x, direction.y, direction.z),
    );
    Ball::new(radius)
        .cast_local_ray(&ray, distance, true)
        .map(|hit| hit / distance)
}
