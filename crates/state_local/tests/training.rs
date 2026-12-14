use game_core::{
    Vec2,
    ai::*,
    geometry::circle_fixture,
    simulation::*,
    training::*,
    wave::{WaveKind, wave_fixture},
};
use state_local::LocalAuthority;

fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).unwrap();
}
fn train(a: &mut LocalAuthority, actor: Actor, command: TrainingCommand) {
    act(a, actor, Command::TrainingV1(command));
}
fn step(a: &mut LocalAuthority, mut ticks: u32) {
    while ticks > 0 {
        let n = ticks.min(120);
        train(a, Actor::System, TrainingCommand::Advance { ticks: n });
        ticks -= n;
    }
}
fn stage(a: &LocalAuthority) -> Stage {
    a.state().training.as_ref().unwrap().stage
}
fn circle(a: &mut LocalAuthority) {
    act(
        a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
}
fn preparing() -> LocalAuthority {
    let mut a = LocalAuthority::memory();
    train(&mut a, Actor::Player, TrainingCommand::Enable);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 5 },
    );
    a
}
fn duel() -> LocalAuthority {
    let mut a = preparing();
    circle(&mut a);
    step(&mut a, 300);
    assert_eq!(stage(&a), Stage::PlayerTurn);
    a
}
fn end(a: &mut LocalAuthority) {
    train(a, Actor::Player, TrainingCommand::EndTurn);
    step(a, 120);
}
fn tactic(a: &mut LocalAuthority, tactic: Tactic) -> (AiJob, ModelResult) {
    train(a, Actor::System, TrainingCommand::QueueTactic);
    let job = a.state().pending_ai[0].clone();
    let result = ModelResult {
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        provider_id: Some("mock-training".into()),
        model: "no-inference".into(),
        response_hash: "a".repeat(64),
        input_tokens: 0,
        output_tokens: 0,
        output: ModelOutput::Tactic { tactic },
        review_judgments: None,
    };
    (job, result)
}

#[test]
fn practice_reset_preserves_history_without_fabricating_outcomes_and_deadline_is_atomic() {
    let mut a = LocalAuthority::memory();
    train(&mut a, Actor::Player, TrainingCommand::Enable);
    circle(&mut a);
    let spent = a.state().player.chalk;
    assert!(spent < INITIAL_CHALK);
    step(&mut a, 120);
    assert_eq!(a.state().tick, 0);
    assert_eq!(stage(&a), Stage::Practice);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 5 },
    );
    assert_eq!(a.state().player.chalk, INITIAL_CHALK);
    assert!(a.state().player.defense.is_none());
    act(
        &mut a,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1000,
            tool: Tool::CircleSimpleV1,
            index: 0,
            points: vec![Vec2::new(0.0, -0.75), Vec2::new(0.2, -0.75)],
            finish: false,
        },
    );
    let deposited = a.state().player.chalk;
    step(&mut a, 300);
    assert_eq!(stage(&a), Stage::PreparationFailed);
    assert!(a.state().pending_stroke.is_none());
    assert_eq!(a.state().player.chalk, deposited);
    assert_eq!(a.state().memory.encounters, 0);
    assert!(a.state().player.defense.is_none());
    a.verify_history().unwrap();
}

#[test]
fn preparation_pauses_exactly_and_neither_legacy_clock_nor_begin_bypasses_it() {
    let mut a = preparing();
    circle(&mut a);
    step(&mut a, 299);
    assert_eq!(stage(&a), Stage::Preparation);
    assert!(
        a.command(Actor::Player, Command::StartTrainingDuel)
            .is_err()
    );
    assert!(
        a.command(Actor::System, Command::Advance { ticks: 120 })
            .is_err()
    );
    assert!(a.command(Actor::Player, Command::Refill).is_err());
    act(&mut a, Actor::System, Command::SetPaused { paused: true });
    let remaining = a.state().training.as_ref().unwrap().remaining_ticks;
    step(&mut a, 120);
    assert_eq!(
        a.state().training.as_ref().unwrap().remaining_ticks,
        remaining
    );
    act(&mut a, Actor::System, Command::SetPaused { paused: false });
    step(&mut a, 1);
    assert_eq!(stage(&a), Stage::PlayerTurn);
    assert_eq!(a.state().tick, 0);
}

#[test]
fn invalid_paid_mark_does_not_spend_turn_valid_mark_does_and_physics_waits_for_end_turn() {
    let mut a = duel();
    let before = a.state().player.chalk;
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::RoundWave,
            points: vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::new(0.0, 0.2)],
        },
    );
    assert!(a.state().player.chalk < before);
    assert!(!a.state().training.as_ref().unwrap().action_used);
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::SawWave,
            points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw),
        },
    );
    assert!(a.state().training.as_ref().unwrap().action_used);
    let chalk = a.state().player.chalk;
    assert!(
        a.command(
            Actor::Player,
            Command::Draw {
                tool: Tool::SawWave,
                points: wave_fixture(PLAYER_CENTER, RIVAL_CENTER, WaveKind::Saw)
            }
        )
        .is_err()
    );
    step(&mut a, 120);
    assert_eq!(a.state().tick, 0);
    assert_eq!(a.state().player.chalk, chalk);
    assert!(
        a.state()
            .rival
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .all(|arc| arc.damage == 0.0)
    );
    end(&mut a);
    assert_eq!(stage(&a), Stage::RivalTurn);
    assert!(
        a.state()
            .rival
            .defense
            .as_ref()
            .unwrap()
            .arcs
            .iter()
            .any(|arc| arc.damage > 0.0)
    );
    assert!(
        a.command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Repair,
                points: vec![PLAYER_CENTER, PLAYER_CENTER + Vec2::X * 0.1]
            }
        )
        .is_err()
    );
    assert!(
        a.command(
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::ProbeWeakArc
            }
        )
        .is_err()
    );
}

#[test]
fn early_held_result_then_one_action_and_finite_scout_resolution() {
    let mut a = duel();
    end(&mut a);
    let (job, result) = tactic(&mut a, Tactic::SendChalkling);
    assert!(
        a.command(
            Actor::System,
            Command::CompleteAi {
                result: result.clone()
            }
        )
        .is_err()
    );
    let tick = a.state().tick;
    step(&mut a, 90);
    assert_eq!(a.state().tick, tick);
    let chalk = a.state().rival.chalk;
    act(
        &mut a,
        Actor::System,
        Command::CompleteAi {
            result: result.clone(),
        },
    );
    assert_eq!(stage(&a), Stage::Resolution);
    assert_eq!(a.state().rival.chalk, chalk - 600);
    assert_eq!(a.state().chalklings.len(), 1);
    assert!(
        a.command(
            Actor::System,
            Command::CompleteAi {
                result: result.clone()
            }
        )
        .is_err()
    );
    step(&mut a, 120);
    assert_eq!(stage(&a), Stage::PlayerTurn);
    end(&mut a);
    assert!(a.state().training.as_ref().unwrap().turn_id > job.observation.training_turn.unwrap());
    assert!(
        a.command(Actor::System, Command::CompleteAi { result })
            .is_err()
    );
    a.verify_history().unwrap();
}

#[test]
fn missing_worker_expires_once_at_bound_and_baseline_never_attacks_while_player_thinks() {
    let mut a = duel();
    step(&mut a, 120);
    assert!(a.drive_rival(true).unwrap().is_empty());
    assert!(a.state().pending_ai.is_empty());
    end(&mut a);
    a.drive_rival(true).unwrap();
    assert_eq!(a.state().pending_ai.len(), 1);
    step(&mut a, 599);
    a.drive_rival(true).unwrap();
    assert_eq!(stage(&a), Stage::RivalTurn);
    let chalk = a.state().rival.chalk;
    step(&mut a, 1);
    a.drive_rival(true).unwrap();
    assert_eq!(stage(&a), Stage::Resolution);
    assert!(a.state().pending_ai.is_empty());
    assert_eq!(a.state().rival.chalk, chalk - 600);
    assert!(a.drive_rival(true).unwrap().is_empty());
    step(&mut a, 120);
    let tick = a.state().tick;
    step(&mut a, 120);
    a.drive_rival(true).unwrap();
    assert_eq!(a.state().tick, tick);
}

#[test]
fn fallback_delay_cannot_charge_twice_and_concession_retires_turn_jobs() {
    let mut a = duel();
    end(&mut a);
    step(&mut a, 89);
    assert!(a.drive_rival(false).unwrap().is_empty());
    step(&mut a, 1);
    let chalk = a.state().rival.chalk;
    a.drive_rival(false).unwrap();
    assert_eq!(a.state().rival.chalk, chalk - 600);
    assert!(a.drive_rival(false).unwrap().is_empty());
    step(&mut a, 120);
    end(&mut a);
    let (_, result) = tactic(&mut a, Tactic::PressureBrace);
    act(&mut a, Actor::Player, Command::Concede);
    assert_eq!(stage(&a), Stage::Outcome);
    assert!(
        a.command(Actor::System, Command::CompleteAi { result })
            .is_err()
    );
    let memory = a.state().memory.clone();
    train(&mut a, Actor::Player, TrainingCommand::Practice);
    assert_eq!(a.state().memory, memory);
    assert_eq!(
        a.rival_memory_summary().current_encounter,
        a.state().encounter
    );
    a.verify_history().unwrap();
}

#[test]
fn checkpoint_restart_preserves_countdown_turn_pending_model_and_duplicate_receipts() {
    let root = std::env::temp_dir().join(format!(
        "rithmatics-training-restart-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("history.json");
    let mut a = LocalAuthority::open(&path).unwrap();
    train(&mut a, Actor::Player, TrainingCommand::Enable);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 30 },
    );
    circle(&mut a);
    step(&mut a, 153);
    act(&mut a, Actor::System, Command::SetPaused { paused: true });
    a.checkpoint().unwrap();
    let snapshot = a.state().clone();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(a.state(), &snapshot);
    act(&mut a, Actor::System, Command::SetPaused { paused: false });
    step(&mut a, 1647);
    end(&mut a);
    let (_, result) = tactic(&mut a, Tactic::ProbeWeakArc);
    step(&mut a, 90);
    a.checkpoint().unwrap();
    let snapshot = a.state().clone();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(a.state(), &snapshot);
    let request = Request {
        id: 90000,
        actor: Actor::System,
        expected_revision: a.state().revision,
        command: Command::CompleteAi { result },
    };
    a.execute(request.clone()).unwrap();
    let snapshot = a.state().clone();
    a.execute(request.clone()).unwrap();
    assert_eq!(a.state(), &snapshot);
    a.checkpoint().unwrap();
    drop(a);
    let mut a = LocalAuthority::open_existing(&path).unwrap();
    a.execute(request).unwrap();
    assert_eq!(a.state(), &snapshot);
    step(&mut a, 120);
    assert_eq!(stage(&a), Stage::PlayerTurn);
    a.verify_history().unwrap();
    drop(a);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn legacy_snapshots_and_observations_do_not_gain_optional_training_fields() {
    let state = State::default();
    assert!(
        !serde_json::to_string(&state)
            .unwrap()
            .contains("\"training\"")
    );
    assert!(
        !serde_json::to_string(&state.rival_observation())
            .unwrap()
            .contains("training_turn")
    );
}

#[test]
fn paused_concession_closes_contact_and_offers_recovery_without_a_resume_step() {
    let mut a = duel();
    act(
        &mut a,
        Actor::Player,
        Command::StrokeChunk {
            stroke_id: 1000,
            tool: Tool::Repair,
            index: 0,
            points: vec![Vec2::new(0.0, -0.75), Vec2::new(0.1, -0.75)],
            finish: false,
        },
    );
    let chalk = a.state().player.chalk;
    act(&mut a, Actor::System, Command::SetPaused { paused: true });
    act(&mut a, Actor::Player, Command::Concede);
    assert_eq!(stage(&a), Stage::Outcome);
    assert!(!a.state().paused);
    assert!(a.state().pending_stroke.is_none());
    assert_eq!(a.state().player.chalk, chalk);
    assert!(a.state().training.as_ref().unwrap().conceded);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 30 },
    );
    assert!(!a.state().training.as_ref().unwrap().conceded);
    assert_eq!(stage(&a), Stage::Preparation);
    assert!(a.state().apprenticeship.is_none());
    a.verify_history().unwrap();
}

#[test]
fn earned_breach_study_repair_and_paid_learned_rematch_use_training_flow() {
    let mut a = LocalAuthority::memory();
    act(&mut a, Actor::Player, Command::BeginApprenticeship);
    train(&mut a, Actor::Player, TrainingCommand::Enable);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 5 },
    );
    circle(&mut a);
    step(&mut a, 300);
    end(&mut a);
    step(&mut a, 90);
    a.drive_rival(false).unwrap();
    step(&mut a, 120);
    let before = a.state().player.defense.clone().unwrap();
    let chalk = a.state().player.chalk;
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::Repair,
            points: before.stroke.clone(),
        },
    );
    assert!(a.state().training.as_ref().unwrap().action_used);
    assert!(a.state().player.chalk < chalk);
    let after = a.state().player.defense.as_ref().unwrap();
    assert!(
        after
            .arcs
            .iter()
            .zip(&before.arcs)
            .any(|(a, b)| a.material > b.material)
    );
    assert!(
        after
            .arcs
            .iter()
            .zip(&before.arcs)
            .all(|(a, b)| a.damage == b.damage)
    );
    for _ in 0..32 {
        if stage(&a) == Stage::Outcome {
            break;
        }
        end(&mut a);
        if stage(&a) == Stage::Outcome {
            break;
        }
        step(&mut a, 90);
        a.drive_rival(false).unwrap();
        step(&mut a, 120);
    }
    assert_eq!(stage(&a), Stage::Outcome);
    assert!(!a.state().training.as_ref().unwrap().conceded);
    assert_eq!(a.state().phase, Phase::Lost);
    assert!(a.last_breach_review().is_some());
    act(&mut a, Actor::Player, Command::StudyBreach { encounter: 1 });
    assert!(
        a.state()
            .apprenticeship
            .as_ref()
            .unwrap()
            .diameter_bracing
            .is_some()
    );
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 5 },
    );
    assert_eq!(a.state().encounter, 2);
    circle(&mut a);
    let chalk = a.state().player.chalk;
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::Brace,
            points: vec![
                PLAYER_CENTER - Vec2::X * 0.32,
                PLAYER_CENTER + Vec2::X * 0.32,
            ],
        },
    );
    assert_eq!(a.state().braces, 1);
    assert!(a.state().player.chalk < chalk);
    step(&mut a, 300);
    assert_eq!(stage(&a), Stage::PlayerTurn);
    a.verify_history().unwrap();
}

#[test]
fn exhausted_invalid_marks_can_pass_instead_of_deadlocking_the_turn() {
    let mut a = LocalAuthority::memory();
    act(
        &mut a,
        Actor::Player,
        Command::SelectTrainingLoadout {
            loadout: game_core::chalk::TrainingLoadout::PRESETS[2],
        },
    );
    train(&mut a, Actor::Player, TrainingCommand::Enable);
    train(
        &mut a,
        Actor::Player,
        TrainingCommand::StartPreparation { seconds: 5 },
    );
    circle(&mut a);
    step(&mut a, 300);
    for _ in 0..5 {
        if a.state().player.chalk == 0 {
            break;
        }
        act(
            &mut a,
            Actor::Player,
            Command::Draw {
                tool: Tool::RoundWave,
                points: vec![PLAYER_CENTER, Vec2::new(1.2, 1.2)],
            },
        );
    }
    assert_eq!(a.state().player.chalk, 0);
    assert!(!a.state().training.as_ref().unwrap().action_used);
    end(&mut a);
    assert_eq!(stage(&a), Stage::RivalTurn);
    a.verify_history().unwrap();
}

#[test]
fn file_and_bridge_results_are_held_before_anticipation_and_through_pause() {
    use sha2::{Digest, Sha256};
    for bridge in [false, true] {
        let root = std::env::temp_dir().join(format!(
            "rithmatics-training-hold-{bridge}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let mut a = duel();
        end(&mut a);
        let (job, result) = tactic(&mut a, Tactic::ProbeWeakArc);
        a.sync_ai(&root).unwrap();
        let payload = if bridge {
            serde_json::json!({"transport_version":1,"stream_id":a.stream_id(),"request_sha256":format!("{:x}",Sha256::digest(serde_json::to_vec(&job).unwrap())),"outcome":{"Result":result}})
        } else {
            serde_json::to_value(&result).unwrap()
        };
        let name = if bridge {
            format!("{}.{}.bridge.json", a.stream_id(), job.id)
        } else {
            format!("{}.result.json", job.id)
        };
        std::fs::write(root.join(name), serde_json::to_vec(&payload).unwrap()).unwrap();
        a.sync_ai(&root).unwrap();
        assert_eq!(stage(&a), Stage::RivalTurn);
        assert!(a.state().projectiles.is_empty());
        step(&mut a, 90);
        act(&mut a, Actor::System, Command::SetPaused { paused: true });
        let chalk = a.state().rival.chalk;
        a.sync_ai(&root).unwrap();
        assert_eq!(stage(&a), Stage::RivalTurn);
        assert_eq!(a.state().rival.chalk, chalk);
        act(&mut a, Actor::System, Command::SetPaused { paused: false });
        a.sync_ai(&root).unwrap();
        assert_eq!(stage(&a), Stage::Resolution);
        assert_eq!(a.state().rival.chalk, chalk - 600);
        a.sync_ai(&root).unwrap();
        assert_eq!(a.state().rival.chalk, chalk - 600);
        a.verify_history().unwrap();
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }
}
