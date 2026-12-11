use game_core::{ai::*, dialogue::LessonId, geometry::circle_fixture, simulation::*};
use state_local::LocalAuthority;

fn response(job: &AiJob) -> ModelResult {
    let context = job.observation.dialogue_context.as_ref().unwrap();
    ModelResult {
        provider_id: None,
        job_id: job.id,
        context_revision: job.observation.revision,
        prompt_version: job.prompt_version.clone(),
        model: "recorded-contract-fixture".into(),
        review_judgments: None,
        response_hash: "a".repeat(64),
        input_tokens: 1,
        output_tokens: 1,
        output: ModelOutput::GuidedDialogue {
            observation: context.facts[0].clone(),
            lesson: context.lessons[0].id,
            text: "A careful circle rewards patience.".into(),
        },
    }
}

#[test]
fn guided_dialogue_context_sources_and_expiry_survive_durable_replay() {
    let directory =
        std::env::temp_dir().join(format!("rithmatics-dialogue-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("history.json");
    let mut authority = LocalAuthority::open(&path).unwrap();
    authority
        .command(Actor::Player, Command::BeginApprenticeship)
        .unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: GUIDED_DIALOGUE_VERSION.into(),
            },
        )
        .unwrap();
    let job = authority.state().pending_ai[0].clone();
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state().pending_ai[0], job);
    authority
        .command(
            Actor::System,
            Command::CompleteAi {
                result: response(&job),
            },
        )
        .unwrap();
    assert_eq!(
        authority
            .state()
            .dialogue_source
            .as_ref()
            .unwrap()
            .lesson
            .id,
        LessonId::DrawCircle
    );
    let expected = authority.state().clone();
    assert!(
        authority
            .command(
                Actor::System,
                Command::CompleteAi {
                    result: response(&job)
                }
            )
            .is_err()
    );
    assert_eq!(authority.state(), &expected);
    authority.checkpoint().unwrap();
    drop(authority);
    let mut authority = LocalAuthority::open_existing(&path).unwrap();
    assert_eq!(authority.state(), &expected);
    authority.verify_history().unwrap();
    authority
        .command(
            Actor::System,
            Command::QueueAiVersioned {
                kind: JobKind::Dialogue,
                prompt_version: GUIDED_DIALOGUE_VERSION.into(),
            },
        )
        .unwrap();
    let stale = authority.state().pending_ai[0].clone();
    authority
        .command(
            Actor::Player,
            Command::Draw {
                tool: Tool::Circle,
                points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
            },
        )
        .unwrap();
    let expected = authority.state().clone();
    assert!(
        authority
            .command(
                Actor::System,
                Command::CompleteAi {
                    result: response(&stale)
                }
            )
            .is_err()
    );
    assert_eq!(authority.state(), &expected);
    authority
        .command(Actor::System, Command::ExpireAi { job_id: stale.id })
        .unwrap();
    assert!(authority.state().dialogue_source.is_none());
    authority.verify_history().unwrap();
    drop(authority);
    std::fs::remove_dir_all(directory).unwrap();
}
