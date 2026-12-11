use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;

#[test]
fn pinned_profile_and_accepted_model_effect_survive_checkpoint_full_audit_and_restart() {
    let directory =
        std::env::temp_dir().join(format!("rithmatics-counterplay-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    authority
        .command(Actor::Player, Command::StartTrainingDuel)
        .unwrap();
    authority.drive_rival(true).unwrap();
    let job = authority.state().pending_ai[0].clone();
    assert_eq!(job.prompt_version, CURRENT_COUNTERPLAY_PROMPT_VERSION);
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state().rival_profile, RivalProfile::CounterplayV1);
    for ticks in [120, 60] {
        authority
            .command(Actor::System, Command::Advance { ticks })
            .unwrap();
    }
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
    authority
        .command(
            Actor::System,
            Command::CompleteAi {
                result: result.clone(),
            },
        )
        .unwrap();
    let expected = authority.state().clone();
    assert_eq!(expected.projectiles[0].tool, Tool::SawWave);
    assert_eq!(expected.last_model_tactic, Some(Tactic::PressureBrace));
    assert!(
        authority
            .command(Actor::System, Command::CompleteAi { result })
            .is_err()
    );
    assert_eq!(authority.state(), &expected);
    authority.verify_history().unwrap();
    authority.checkpoint().unwrap();
    drop(authority);
    let restored = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(restored.state(), &expected);
    restored.verify_history().unwrap();
    drop(restored);
    std::fs::remove_dir_all(directory).unwrap();
}
