use game_core::{ai::*, chalkling::*, geometry::circle_fixture, simulation::*};

fn execute(state: &mut State, actor: Actor, command: Command) -> Vec<Event> {
    let events = state.decide(&request(state, actor, command)).unwrap();
    for event in &events {
        state.apply(event);
    }
    events
}

fn request(state: &State, actor: Actor, command: Command) -> Request {
    Request {
        id: state.revision + 1,
        expected_revision: state.revision,
        actor,
        command,
    }
}

fn prepared(training: bool) -> State {
    let mut state = State::default();
    execute(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Circle,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    execute(
        &mut state,
        Actor::Player,
        if training {
            Command::StartTrainingDuel
        } else {
            Command::StartDuel
        },
    );
    execute(&mut state, Actor::System, Command::Advance { ticks: 120 });
    execute(&mut state, Actor::System, Command::Advance { ticks: 60 });
    state
}

#[test]
fn new_profile_changes_actual_travel_and_local_damage_while_legacy_is_unchanged() {
    for (training, tactic, tool, flight, damage) in [
        (false, Tactic::ProbeWeakArc, Tool::RoundWave, 30, 3.0),
        (false, Tactic::PressureBrace, Tool::RoundWave, 30, 3.0),
        (true, Tactic::ProbeWeakArc, Tool::RoundWave, 30, 3.0),
        (true, Tactic::PressureBrace, Tool::SawWave, 42, 4.0),
    ] {
        let mut state = prepared(training);
        execute(&mut state, Actor::Rival, Command::RivalPlan { tactic });
        let projectile = state.projectiles[0].clone();
        assert_eq!(projectile.tool, tool);
        assert_eq!(projectile.impact_tick - projectile.launched_tick, flight);
        assert_eq!(state.rival.chalk, INITIAL_CHALK - 600);
        let before = state.player.defense.clone().unwrap();
        execute(
            &mut state,
            Actor::System,
            Command::Advance {
                ticks: flight as u32 - 1,
            },
        );
        assert_eq!(state.player.defense.as_ref().unwrap(), &before);
        execute(&mut state, Actor::System, Command::Advance { ticks: 1 });
        let after = state.player.defense.as_ref().unwrap();
        for arc in 0..before.arcs.len() {
            assert_eq!(
                after.arcs[arc].damage - before.arcs[arc].damage,
                if arc == projectile.target_arc {
                    damage
                } else {
                    0.0
                }
            );
        }
    }
}

#[test]
fn both_wave_responses_have_real_scout_interception_counterplay() {
    for tactic in [Tactic::ProbeWeakArc, Tactic::PressureBrace] {
        let mut state = prepared(true);
        let mut preview = state.clone();
        execute(&mut preview, Actor::Rival, Command::RivalPlan { tactic });
        let wave = &preview.projectiles[0];
        let guard = wave.to + (wave.from - wave.to).normalize() * 0.08;
        execute(
            &mut state,
            Actor::Player,
            Command::Draw {
                tool: Tool::Chalkling,
                points: ScoutSketch::diamond(guard)
                    .outline
                    .iter()
                    .map(|point| *point + guard)
                    .collect(),
            },
        );
        assert_eq!(state.chalklings.len(), 1);
        execute(
            &mut state,
            Actor::Player,
            Command::OrderScouts {
                order: ScoutOrder::Hold,
            },
        );
        let before = state.player.defense.clone();
        execute(&mut state, Actor::Rival, Command::RivalPlan { tactic });
        execute(&mut state, Actor::System, Command::Advance { ticks: 42 });
        assert_eq!(state.player.defense, before);
        assert!(state.chalklings.is_empty());
        assert!(state.projectiles.is_empty());
    }
}

#[test]
fn profile_is_pinned_at_start_and_cannot_change_during_an_encounter() {
    let mut state = prepared(true);
    assert_eq!(state.rival_profile, RivalProfile::CounterplayV1);
    assert_eq!(state.rival_observation().rival_profile, state.rival_profile);
    for actor in [Actor::Player, Actor::System, Actor::Rival] {
        assert!(
            state
                .decide(&request(&state, actor, Command::StartTrainingDuel))
                .is_err()
        );
    }
    state.rival.chalk = 599;
    assert!(matches!(
        state.decide(&request(
            &state,
            Actor::Rival,
            Command::RivalPlan {
                tactic: Tactic::PressureBrace
            }
        )),
        Err(CommandError::NoChalk)
    ));
    assert_eq!(state.rival.chalk, 599);
    assert!(state.projectiles.is_empty());
    execute(&mut state, Actor::Player, Command::Concede);
    execute(&mut state, Actor::Player, Command::Rematch);
    assert_eq!(state.rival_profile, RivalProfile::LegacyV2);
    assert_eq!(state.memory.encounters, 1);
}

#[test]
fn profile_selects_the_matching_prompt_and_rejects_cross_profile_jobs() {
    for training in [false, true] {
        let mut state = prepared(training);
        let (_, queued) = next_rival_command(&state, true).unwrap();
        execute(&mut state, Actor::System, queued);
        let job = state.pending_ai[0].clone();
        assert_eq!(
            job.prompt_version,
            if training {
                CURRENT_COUNTERPLAY_PROMPT_VERSION
            } else {
                CURRENT_PROMPT_VERSION
            }
        );
        let result = ModelResult {
            provider_id: None,
            job_id: job.id,
            context_revision: job.observation.revision,
            prompt_version: job.prompt_version,
            model: "recorded-contract-fixture".into(),
            review_judgments: None,
            response_hash: "a".repeat(64),
            input_tokens: 1,
            output_tokens: 1,
            output: ModelOutput::Tactic {
                tactic: Tactic::PressureBrace,
            },
        };
        let mut wrong_profile = state.clone();
        wrong_profile.pending_ai[0].observation.rival_profile = if training {
            RivalProfile::LegacyV2
        } else {
            RivalProfile::CounterplayV1
        };
        assert!(
            wrong_profile
                .decide(&request(
                    &wrong_profile,
                    Actor::System,
                    Command::CompleteAi {
                        result: result.clone()
                    }
                ))
                .is_err()
        );
        execute(&mut state, Actor::System, Command::CompleteAi { result });
        assert_eq!(
            state.projectiles[0].tool,
            if training {
                Tool::SawWave
            } else {
                Tool::RoundWave
            }
        );
        assert_eq!(
            state.last_model_tactic,
            if training {
                Some(Tactic::PressureBrace)
            } else {
                None
            }
        );
        execute(&mut state, Actor::Player, Command::Concede);
        execute(&mut state, Actor::Player, Command::Rematch);
        assert_eq!(
            state.rival_observation().last_model_tactic,
            state.last_model_tactic
        );
        assert_eq!(
            state.last_model_tactic,
            if training {
                Some(Tactic::PressureBrace)
            } else {
                None
            }
        );
    }
}
