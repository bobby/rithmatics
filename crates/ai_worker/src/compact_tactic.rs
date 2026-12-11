//! Lossless transport tables, not a new geometry analysis or action policy.
use game_core::{Vec2, simulation::*};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
struct SpatialTables {
    center: Vec2,
    radius: f32,
    arc_columns: [&'static str; 5],
    arcs: Vec<(usize, Vec2, f32, f32, f32)>,
    scout_columns: [&'static str; 4],
    scouts: Vec<(u64, Actor, Vec2, f32)>,
    candidate_columns: [&'static str; 4],
    candidates: Vec<(Tactic, Vec2, Vec2, usize)>,
}

pub(crate) fn encode(observation: &RivalObservation) -> String {
    // Typed JSON keeps shortest f32 decimals instead of first widening to f64.
    let mut result: Value = serde_json::from_str(
        &serde_json::to_string(observation).expect("serializable observation"),
    )
    .expect("typed JSON");
    if let Some(spatial) = &observation.spatial {
        let tables = SpatialTables {
            center: spatial.player_circle.center,
            radius: spatial.player_circle.radius,
            arc_columns: ["index", "point_xy_m", "quality", "support", "remaining"],
            arcs: spatial
                .player_circle
                .arcs
                .iter()
                .map(|a| (a.index, a.point, a.quality, a.support, a.remaining))
                .collect(),
            scout_columns: ["id", "owner", "position_xy_m", "radius_m"],
            scouts: spatial
                .scouts
                .iter()
                .map(|s| (s.id, s.owner, s.position, s.radius))
                .collect(),
            candidate_columns: ["tactic", "from_xy_m", "to_xy_m", "target_arc"],
            candidates: spatial
                .candidates
                .iter()
                .map(|p| (p.tactic, p.from, p.to, p.target_arc))
                .collect(),
        };
        result["spatial"] = serde_json::from_str(
            &serde_json::to_string(&tables).expect("serializable spatial tables"),
        )
        .expect("typed spatial JSON");
    }
    serde_json::to_string(&result).expect("compact observation JSON")
}
