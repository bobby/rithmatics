//! Engine- and backend-independent chalk combat. Values use meters and logical ticks.
pub mod ai;
pub mod binding;
pub mod chalk;
pub mod chalkling;
pub mod conversation;
pub mod dialogue;
pub mod drawing;
pub mod geometry;
pub mod memory;
pub mod physics;
pub mod simulation;
pub mod stroke;
pub mod training;
pub mod wave;

pub use glam::{Vec2, Vec3};

pub const RULESET: &str = "demo-adaptation-v2";
pub const SCHEMA_VERSION: u32 = 2;
