//! Synthetic accepted-state diagnostics. No inference or provider I/O.
use game_core::{Vec2, ai::*, chalkling::ScoutOrder, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;
use std::path::Path;
const CASES: [&str; 4] = [
    "plain",
    "braced-after-probe",
    "scout-on-line",
    "scout-off-line",
];
fn command(a: &mut LocalAuthority, c: Command) {
    a.command(Actor::Player, c).unwrap();
}
fn advance(a: &mut LocalAuthority) {
    for ticks in [120, 60] {
        a.command(Actor::System, Command::Advance { ticks })
            .unwrap();
    }
}
fn setup(a: &mut LocalAuthority, name: &str) {
    setup_version(a, name, CURRENT_COUNTERPLAY_PROMPT_VERSION);
}
fn setup_version(a: &mut LocalAuthority, name: &str, version: &str) {
    let circle = || Command::Draw {
        tool: Tool::CircleSimpleV1,
        points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
    };
    if name == "braced-after-probe" {
        command(a, circle());
        command(a, Command::StartTrainingDuel);
        advance(a);
        a.command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Tactic,
                prompt_version: CURRENT_COUNTERPLAY_PROMPT_VERSION.into(),
            },
        )
        .unwrap();
        let job = &a.state().pending_ai[0];
        let seed = ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "synthetic-fixture-not-live".into(),
            response_hash: "0".repeat(64),
            input_tokens: 0,
            output_tokens: 0,
            output: ModelOutput::Tactic {
                tactic: Tactic::ProbeWeakArc,
            },
            review_judgments: None,
        };
        a.command(Actor::System, Command::CompleteAi { result: seed })
            .unwrap();
        command(a, Command::Concede);
        command(a, Command::Rematch);
    }
    command(a, circle());
    if name == "braced-after-probe" {
        command(
            a,
            Command::Draw {
                tool: Tool::Brace,
                points: vec![
                    PLAYER_CENTER - Vec2::Y * 0.32,
                    PLAYER_CENTER + Vec2::Y * 0.32,
                ],
            },
        );
    }
    if name.starts_with("scout-") {
        let defense = a.state().player.defense.as_ref().unwrap();
        let target = defense.point_on_arc(a.state().rival_observation().player_weak_arc.unwrap());
        let center = if name == "scout-on-line" {
            target + (RIVAL_CENTER - target).normalize() * 0.08
        } else {
            PLAYER_CENTER - Vec2::X * 0.4
        };
        let points = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X, Vec2::Y]
            .map(|p| center + p * 0.04)
            .to_vec();
        command(
            a,
            Command::Draw {
                tool: Tool::Chalkling,
                points,
            },
        );
        command(
            a,
            Command::OrderScouts {
                order: ScoutOrder::Hold,
            },
        );
    }
    command(a, Command::StartTrainingDuel);
    advance(a);
    a.command(
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Tactic,
            prompt_version: version.into(),
        },
    )
    .unwrap();
}
fn step(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let request = Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor,
        command,
    };
    let events = state.decide(&request).unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}
fn rollout(state: &State, tactic: Tactic) -> Value {
    let mut branch = state.clone();
    let job = branch.pending_ai[0].id;
    let mut events = step(
        &mut branch,
        Actor::System,
        Command::ExpireAi { job_id: job },
    );
    events.extend(step(
        &mut branch,
        Actor::Rival,
        Command::RivalPlan { tactic },
    ));
    let after_action = branch.clone();
    for _ in 0..3 {
        if branch.phase != Phase::Dueling {
            break;
        }
        events.extend(step(
            &mut branch,
            Actor::System,
            Command::Advance { ticks: 120 },
        ));
    }
    let damage: f32 = events
        .iter()
        .filter_map(|e| {
            if let Event::ArcDamaged {
                actor: Actor::Player,
                damage,
                ..
            } = e
            {
                Some(*damage)
            } else {
                None
            }
        })
        .sum();
    let mut observed_tick = state.tick;
    let mut first_damage = None;
    for event in &events {
        match event {
            Event::TickAdvanced { tick } => observed_tick = *tick,
            Event::ArcDamaged {
                actor: Actor::Player,
                ..
            } if first_damage.is_none() => first_damage = Some(observed_tick - state.tick),
            _ => {}
        }
    }
    json!({"tactic":tactic,"horizon_ticks":360,"player_arc_damage":damage,"first_player_arc_damage_after_ticks":first_damage,"rival_chalk_spent":state.rival.chalk-branch.rival.chalk,"after_action":after_action,"events":events,"final_state":branch})
}
fn report(a: &LocalAuthority, name: &str) -> Value {
    let state = a.state();
    let branches: Vec<_> = state
        .rival_observation()
        .legal_tactics
        .iter()
        .map(|&t| rollout(state, t))
        .collect();
    let mut baseline = state.clone();
    let job = baseline.pending_ai[0].id;
    step(
        &mut baseline,
        Actor::System,
        Command::ExpireAi { job_id: job },
    );
    json!({"case":name,"job":state.pending_ai[0],"baseline":next_rival_command(&baseline,false),"rollouts":branches,"setup":"synthetic accepted commands; braced-after-probe uses an explicitly synthetic accepted model seed, not a live inference","future":"one rival action; idle human; no further rival decisions; not a learned world model or optimal interactive policy"})
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() < 2
        || !["prepare", "prepare-spatial", "prepare-compact", "apply"].contains(&args[0].as_str())
        || (args[0].starts_with("prepare") && args.len() != 2)
        || (args[0] == "apply" && (args.len() != 3 || !CASES.contains(&args[2].as_str())))
    {
        return Err(
            "Usage: tactic_choice_eval prepare|prepare-spatial|prepare-compact FRESH_DIRECTORY | apply DIRECTORY CASE".into(),
        );
    }
    let root = Path::new(&args[1]);
    if args[0].starts_with("prepare") {
        std::fs::create_dir(root)?;
        for name in CASES {
            let directory = root.join(name);
            std::fs::create_dir(&directory)?;
            let mut a = LocalAuthority::open(directory.join("history.json"))?;
            if args[0] == "prepare-compact" {
                setup_version(&mut a, name, COMPACT_SPATIAL_TACTIC_VERSION);
            } else if args[0] == "prepare-spatial" {
                setup_version(&mut a, name, SPATIAL_TACTIC_VERSION);
            } else {
                setup(&mut a, name);
            }
            a.sync_ai(&directory.join("history.ai"))?;
            std::fs::write(
                directory.join("prepared.json"),
                serde_json::to_vec_pretty(&report(&a, name))?,
            )?;
            a.verify_history()?;
        }
    } else {
        let directory = root.join(&args[2]);
        let path = directory.join("history.json");
        let mut a = LocalAuthority::open_existing(&path)?;
        let cursor = a.batches().len();
        a.sync_ai(&directory.join("history.ai"))?;
        let events: Vec<_> = a.batches()[cursor..]
            .iter()
            .flat_map(|batch| batch.events.clone())
            .collect();
        if !a.state().pending_ai.is_empty()
            || !events
                .iter()
                .any(|e| matches!(e, Event::AiCompleted { .. }))
        {
            return Err("No accepted real provider result".into());
        }
        a.checkpoint()?;
        a.verify_history()?;
        let expected = a.state().clone();
        drop(a);
        let reopened = LocalAuthority::open_existing(&path)?;
        if reopened.state() != &expected {
            return Err("Restart mismatch".into());
        }
        std::fs::write(
            directory.join("accepted.json"),
            serde_json::to_vec_pretty(
                &json!({"events":events,"state":expected,"replay_matches":true,"clock":"frozen at due tick during HTTP; not a realtime integration test"}),
            )?,
        )?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_position_alias_has_real_different_wave_outcomes() {
        let mut on = LocalAuthority::memory();
        setup(&mut on, "scout-on-line");
        let mut off = LocalAuthority::memory();
        setup(&mut off, "scout-off-line");
        assert_eq!(on.state().pending_ai[0], off.state().pending_ai[0]);
        assert_eq!(
            rollout(on.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            0.0
        );
        assert_eq!(
            rollout(off.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            3.0
        );
    }
    #[test]
    fn spatial_pair_exposes_positions_without_changing_legacy_observations_or_outcomes() {
        let mut on = LocalAuthority::memory();
        setup_version(&mut on, "scout-on-line", SPATIAL_TACTIC_VERSION);
        let mut off = LocalAuthority::memory();
        setup_version(&mut off, "scout-off-line", SPATIAL_TACTIC_VERSION);
        let mut a = on.state().pending_ai[0].clone();
        let mut b = off.state().pending_ai[0].clone();
        assert_ne!(a.observation.spatial, b.observation.spatial);
        let visible = a.observation.spatial.take().unwrap();
        b.observation.spatial = None;
        assert_eq!(a, b);
        assert_eq!(visible.player_circle.arcs.len(), 48);
        assert_eq!(visible.scouts.len(), 1);
        assert_eq!(
            rollout(on.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            0.0
        );
        assert_eq!(
            rollout(off.state(), Tactic::ProbeWeakArc)["player_arc_damage"],
            3.0
        );
        on.verify_history().unwrap();
        off.verify_history().unwrap();
    }

    #[test]
    fn spatial_paths_match_authoritative_attacks_and_only_legal_candidates_are_exposed() {
        for name in CASES {
            let mut a = LocalAuthority::memory();
            setup_version(&mut a, name, SPATIAL_TACTIC_VERSION);
            let state = a.state();
            let job = &state.pending_ai[0];
            let spatial = job.observation.spatial.as_ref().unwrap();
            assert_eq!(
                spatial.candidates.len(),
                job.observation.legal_tactics.len()
            );
            for path in &spatial.candidates {
                let mut branch = state.clone();
                step(
                    &mut branch,
                    Actor::System,
                    Command::ExpireAi { job_id: job.id },
                );
                step(
                    &mut branch,
                    Actor::Rival,
                    Command::RivalPlan {
                        tactic: path.tactic,
                    },
                );
                if path.tactic == Tactic::SendChalkling {
                    let scout = branch
                        .chalklings
                        .iter()
                        .find(|c| c.owner == Actor::Rival)
                        .unwrap();
                    assert_eq!(scout.position_at(branch.tick), path.from);
                    if let game_core::chalkling::ScoutMode::Attacking { to, target_arc, .. } =
                        scout.mode
                    {
                        assert_eq!((to, target_arc), (path.to, path.target_arc));
                    } else {
                        panic!("new scout must attack");
                    }
                } else {
                    let wave = branch.projectiles.last().unwrap();
                    assert_eq!(
                        (wave.from, wave.to, wave.target_arc),
                        (path.from, path.to, path.target_arc)
                    );
                }
            }
            // Private supply mutations cannot change the queued provider observation.
            let mut private = state.clone();
            step(
                &mut private,
                Actor::System,
                Command::ExpireAi { job_id: job.id },
            );
            let mut other = private.clone();
            other.player.chalk = 1;
            other.training_loadout = Some(game_core::chalk::TrainingLoadout::PRESETS[2]);
            let queue = Command::QueueAiVersioned {
                kind: JobKind::Tactic,
                prompt_version: SPATIAL_TACTIC_VERSION.into(),
            };
            step(&mut private, Actor::System, queue.clone());
            step(&mut other, Actor::System, queue);
            assert_eq!(private.pending_ai, other.pending_ai);
        }
    }

    #[test]
    fn spatial_result_and_observation_survive_checkpoint_full_audit_and_reopen() {
        for version in [SPATIAL_TACTIC_VERSION, COMPACT_SPATIAL_TACTIC_VERSION] {
            check_spatial_recovery(version);
        }
    }

    fn check_spatial_recovery(version: &str) {
        let root = std::env::temp_dir().join(format!(
            "rithmatics-spatial-tactic-test-{version}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("history.json");
        let mut a = LocalAuthority::open(&path).unwrap();
        setup_version(&mut a, "scout-on-line", version);
        let job = a.state().pending_ai[0].clone();
        a.checkpoint().unwrap();
        drop(a);
        let mut a = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(a.state().pending_ai[0], job);
        let result = ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version.clone(),
            model: "recorded-spatial-fixture-not-live".into(),
            response_hash: "a".repeat(64),
            input_tokens: 0,
            output_tokens: 0,
            output: ModelOutput::Tactic {
                tactic: Tactic::ProbeWeakArc,
            },
            review_judgments: None,
        };
        a.command(Actor::System, Command::CompleteAi { result })
            .unwrap();
        assert!(a.state().pending_ai.is_empty());
        assert_eq!(a.state().last_model_tactic, Some(Tactic::ProbeWeakArc));
        command(&mut a, Command::Concede);
        command(&mut a, Command::Rematch);
        setup_version(&mut a, "plain", version);
        assert_eq!(
            a.state().pending_ai[0].observation.last_model_tactic,
            Some(Tactic::ProbeWeakArc)
        );
        a.checkpoint().unwrap();
        a.verify_history().unwrap();
        let expected = a.state().clone();
        drop(a);
        let a = LocalAuthority::open_existing(&path).unwrap();
        assert_eq!(a.state(), &expected);
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn spatial_version_is_tactic_only_and_legacy_profile_cannot_request_it() {
        for version in [SPATIAL_TACTIC_VERSION, COMPACT_SPATIAL_TACTIC_VERSION] {
            assert!(prompt_matches_job(
                version,
                RivalProfile::CounterplayV1,
                JobKind::Tactic
            ));
            for kind in [JobKind::Dialogue, JobKind::DialogueReview] {
                assert!(!prompt_matches_job(
                    version,
                    RivalProfile::CounterplayV1,
                    kind
                ));
            }
            assert!(!prompt_matches_job(
                version,
                RivalProfile::LegacyV2,
                JobKind::Tactic
            ));
        }
    }

    #[test]
    fn compact_jobs_preserve_every_visible_value_and_the_held_guard_distinction() {
        let mut compact = Vec::new();
        for name in CASES {
            let mut old = LocalAuthority::memory();
            let mut new = LocalAuthority::memory();
            setup_version(&mut old, name, SPATIAL_TACTIC_VERSION);
            setup_version(&mut new, name, COMPACT_SPATIAL_TACTIC_VERSION);
            assert_eq!(
                old.state().pending_ai[0].observation,
                new.state().pending_ai[0].observation
            );
            compact.push(new.state().pending_ai[0].observation.clone());
            new.verify_history().unwrap();
        }
        assert_ne!(compact[2], compact[3]);
    }

    #[test]
    fn all_prepared_actions_are_legal_and_setup_history_is_accepted() {
        for name in CASES {
            let mut a = LocalAuthority::memory();
            setup(&mut a, name);
            a.verify_history().unwrap();
            let evidence = report(&a, name);
            assert_eq!(evidence["rollouts"].as_array().unwrap().len(), 3);
            for r in evidence["rollouts"].as_array().unwrap() {
                assert_eq!(r["rival_chalk_spent"], 600);
            }
        }
    }
}
