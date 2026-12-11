//! Opt-in wall-clock evaluation using the same authority scheduler as the Godot adapter.
use game_core::{Vec2, ai::*, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command as ProcessCommand},
    thread,
    time::{Duration, Instant},
};

struct Worker(Option<Child>);
impl Worker {
    fn stop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(args.len() == 2 || (args.len() == 3 && args[2] == "counterplay")) {
        return Err(
            "Usage: realtime_rival_eval FRESH_DIRECTORY WORKER_BINARY [counterplay]".into(),
        );
    }
    let directory = PathBuf::from(&args[0]);
    let path = directory.join("history.json");
    if path.exists() {
        return Err("Use a fresh evaluation directory; existing history is not replaced.".into());
    }
    let spool = directory.join("history.ai");
    fs::create_dir_all(&spool)?;
    let mut authority = LocalAuthority::open(&path)?;
    let mut worker = Worker(Some(
        ProcessCommand::new(&args[1])
            .arg("--watch")
            .arg(&spool)
            .spawn()?,
    ));
    let mut cases: Vec<Value> = Vec::new();
    for pattern in ["plain", "braced", "unavailable"] {
        if pattern == "unavailable" {
            worker.stop();
        }
        if authority.state().phase == Phase::Dueling {
            authority.command(Actor::Player, Command::Concede)?;
            authority.command(Actor::Player, Command::Rematch)?;
        }
        authority.command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )?;
        if pattern == "braced" {
            authority.command(
                Actor::Player,
                Command::Draw {
                    tool: Tool::Brace,
                    points: vec![
                        PLAYER_CENTER - Vec2::Y * 0.32,
                        PLAYER_CENTER + Vec2::Y * 0.32,
                    ],
                },
            )?;
        }
        authority.command(
            Actor::Player,
            if args.len() == 3 {
                Command::StartTrainingDuel
            } else {
                Command::StartDuel
            },
        )?;
        let first_batch = authority.batches().len();
        let due = authority.state().next_rival_tick;
        let started = Instant::now();
        let mut queued = None;
        let mut ready_seen_tick = None;
        let mut accepted = Vec::new();
        let mut attacks = Vec::new();
        let mut fallback = false;
        let mut cursor = first_batch;
        loop {
            if started.elapsed() > Duration::from_secs(8) {
                return Err("No tactical action by wall-clock evaluation limit.".into());
            }
            let target = (started.elapsed().as_secs_f64() * 60.0) as u64;
            while authority.state().tick < target {
                let ticks = (target - authority.state().tick).min(15) as u32;
                authority.command(Actor::System, Command::Advance { ticks })?;
            }
            authority.sync_ai(&spool)?;
            authority.drive_rival(true)?;
            authority.sync_ai(&spool)?;
            for batch in &authority.batches()[cursor..] {
                fallback |= matches!(batch.request.command, Command::RivalPlan { .. });
                for event in &batch.events {
                    match event {
                        Event::AiRequested { job } if job.kind == JobKind::Tactic => queued = Some(job.clone()),
                        Event::AiCompleted { result } => accepted.push(json!({"job": queued.as_ref().ok_or("missing tactic request")?, "result":result})),
                        Event::ProjectileLaunched { .. } | Event::ScoutCreated { .. } => attacks.push(event.clone()),
                        _ => {}
                    }
                }
            }
            cursor = authority.batches().len();
            if ready_seen_tick.is_none()
                && queued
                    .as_ref()
                    .is_some_and(|job| spool.join(format!("{}.result.json", job.id)).exists())
            {
                ready_seen_tick = Some(authority.state().tick);
            }
            if fallback || !accepted.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        let attack_tick = authority.state().tick;
        let attack_seconds = started.elapsed().as_secs_f64();
        let requested = queued.ok_or("no scheduled tactical request was recorded")?;
        if attack_tick < due || attack_tick > due + TACTIC_GRACE_TICKS + 15 {
            return Err("Attack escaped the declared due/grace timing window.".into());
        }
        authority.command(Actor::System, Command::SetPaused { paused: true })?;
        if pattern != "unavailable" {
            authority.command(
                Actor::System,
                Command::QueueAiVersioned {
                    kind: JobKind::Dialogue,
                    prompt_version: authority.state().rival_profile.prompt_version().into(),
                },
            )?;
            let job = authority
                .state()
                .pending_ai
                .iter()
                .find(|j| j.kind == JobKind::Dialogue)
                .ok_or("no dialogue job")?
                .clone();
            let began = Instant::now();
            let cursor = authority.batches().len();
            loop {
                authority.sync_ai(&spool)?;
                if !authority.state().pending_ai.iter().any(|j| j.id == job.id) {
                    break;
                }
                if began.elapsed() > Duration::from_secs(20) {
                    return Err("Dialogue evaluation deadline exceeded.".into());
                }
                thread::sleep(Duration::from_millis(100));
            }
            for result in authority.batches()[cursor..].iter().flat_map(|b| &b.events) {
                if let Event::AiCompleted { result } = result {
                    accepted.push(json!({"job":job, "result":result}));
                }
            }
        }
        let expected = authority.state().clone();
        drop(authority);
        authority = LocalAuthority::open(&path)?;
        if authority.state() != &expected {
            return Err("Restart changed the real-time outcome.".into());
        }
        let case = json!({"pattern":pattern, "queued_job":requested, "due_tick":due,
            "attack_tick":attack_tick, "ready_seen_tick":ready_seen_tick, "elapsed_seconds":attack_seconds, "fallback":fallback,
            "ai_requests":authority.state().ai_jobs_requested, "dialogue":authority.state().dialogue,
            "memory":authority.state().memory, "accepted":accepted, "replay_matches":true});
        let mut case = case;
        case["profile"] = json!(authority.state().rival_profile);
        case["attacks"] = json!(attacks);
        cases.push(case);
        fs::write(
            directory.join("realtime.json"),
            serde_json::to_vec_pretty(&json!({"cases":cases}))?,
        )?;
        if pattern != "unavailable"
            && (fallback || cases.last().unwrap()["accepted"].as_array().unwrap().len() != 2)
        {
            return Err(
                "The live model missed its window or dialogue was rejected; evidence is retained."
                    .into(),
            );
        }
        if pattern == "unavailable" && (!fallback || authority.state().ai_jobs_requested != 1) {
            return Err("Unavailable worker did not produce one bounded fallback.".into());
        }
    }
    Ok(())
}
