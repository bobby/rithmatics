//! Local diagnostic timing, outside the deterministic core. No headset frame-budget claim.
use game_core::{RULESET, Vec2, geometry::*};
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        return Err("Usage: circle_topology_profile [ITERATIONS 10..10000]".into());
    }
    let iterations: usize = args.first().map(|s| s.parse()).transpose()?.unwrap_or(100);
    if !(10..=10_000).contains(&iterations) {
        return Err("iterations must be 10..10000".into());
    }
    let circle = circle_fixture(Vec2::ZERO, 0.32, 0.15);
    let dense: Vec<_> = (0..4096)
        .map(|i| {
            let t = i as f32 / 4095.0 * std::f32::consts::TAU;
            Vec2::new(t.cos(), t.sin()) * 0.32
        })
        .collect();
    let mut crossing = circle_fixture(Vec2::ZERO, 0.32, 0.0);
    crossing[40..52].reverse();
    let mut dense_crossing = dense.clone();
    dense_crossing[2048..2060].reverse();
    let mut cases = Vec::new();
    for (name, points, expected) in [
        ("flawed-193", circle, true),
        ("simple-4096", dense, true),
        ("crossed-193", crossing, false),
        ("crossed-4096", dense_crossing, false),
    ] {
        let mut elapsed = Vec::with_capacity(iterations);
        for _ in 0..iterations {
            let start = Instant::now();
            let result = Defense::analyze_simple_v1(black_box(&points));
            elapsed.push(start.elapsed().as_secs_f64() * 1_000_000.0);
            if black_box(result).is_ok() != expected {
                return Err(format!("unexpected recognition: {name}").into());
            }
        }
        elapsed.sort_by(f64::total_cmp);
        cases.push(serde_json::json!({"case":name,"points":points.len(),"accepted":expected,"iterations":iterations,"median_us":elapsed[iterations/2],"p95_us":elapsed[(iterations*95).div_ceil(100)-1],"max_us":elapsed[iterations-1]}));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"ruleset":RULESET,"tool":"CircleSimpleV1","arch":std::env::consts::ARCH,"os":std::env::consts::OS,"debug_assertions":cfg!(debug_assertions),"scope":"whole recognizer per fixture on this host, not frame pacing or a worst-case guarantee","cases":cases})
        )?
    );
    Ok(())
}
