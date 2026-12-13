use ai_worker::{
    atomic_review_request, dialogue_request, experimental_savant_request,
    parse_atomic_review_response, parse_chat_response, review_request,
};
use game_core::{ai::*, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;

fn act(a: &mut LocalAuthority, actor: Actor, command: Command) {
    a.command(actor, command).unwrap();
}
fn queue(a: &mut LocalAuthority) -> AiJob {
    let memory = Box::new(a.rival_memory_summary());
    act(
        a,
        Actor::System,
        Command::QueueRivalConversationV1 { memory },
    );
    a.state().pending_ai[0].clone()
}
fn chat(job: &AiJob, output: Value) -> ModelResult {
    parse_chat_response(job,json!({"model":"synthetic-no-inference","usage":{"prompt_tokens":1,"completion_tokens":1},"choices":[{"finish_reason":"stop","message":{"content":output.to_string()}}]})).unwrap()
}
#[test]
fn conversation_formatter_and_batched_review_preserve_anchor_and_unchanged_thresholds() {
    let mut a = LocalAuthority::memory();
    act(
        &mut a,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    );
    act(&mut a, Actor::Player, Command::StartTrainingDuel);
    act(&mut a, Actor::Player, Command::Concede);
    act(&mut a, Actor::Player, Command::Rematch);
    let root = queue(&mut a);
    let mut job = root.clone();
    let anchor = root.observation.dialogue_context.as_ref().unwrap().facts[0].clone();
    assert!(anchor.contains("duel 1, you conceded"));
    for round in 0..2 {
        let body = dialogue_request(&job, "synthetic-generator");
        let context: Value =
            serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(context["evidence"]["conversation"]["paused"], false);
        assert_eq!(context["evidence"]["conversation"]["intent"], "Rematch");
        assert_eq!(
            body["response_format"]["json_schema"]["schema"]["properties"]["observation"]["enum"],
            json!([anchor])
        );
        assert!(body["messages"].to_string().contains("prose itself"));
        let result = chat(
            &job,
            json!({"observation":anchor,"lesson":"PlanRematch","text":"You conceded duel 1. Draw a closed circle before our next duel."}),
        );
        act(&mut a, Actor::System, Command::CompleteAi { result });
        job = a.state().pending_ai[0].clone();
        let atomic = atomic_review_request(&job, "synthetic-classifier").unwrap();
        assert_eq!(
            atomic["state"]["trusted_sources"]["evidence"]["conversation"],
            context["evidence"]["conversation"]
        );
        assert!(
            atomic["state"]["trusted_sources"]["accepted_facts"]
                .as_array()
                .unwrap()
                .contains(&json!("This duel is in preparation."))
        );
        assert_eq!(context["facts"], json!([anchor]));

        assert!(
            atomic["questions"]["lesson"]["instructions"]
                .as_str()
                .unwrap()
                .contains("generic advice")
        );
        assert!(
            review_request(&job, "synthetic-chat-review")["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("paused=false")
        );
        let scores = if round == 0 { 0.89 } else { 0.99 };
        let review=parse_atomic_review_response(&job,json!({"model":"synthetic-no-inference","usage":{"input_tokens":1,"output_tokens":0},"answers":{
            "facts":{"type":"noul","noul":0.99},"rules":{"type":"noul","noul":0.99},"roles":{"type":"noul","noul":scores},"lesson":{"type":"noul","noul":0.99}}})).unwrap();
        assert_eq!(
            review.output.review_verdict(),
            Some(if round == 0 {
                ReviewVerdict::Unclear
            } else {
                ReviewVerdict::Supported
            })
        );
        act(
            &mut a,
            Actor::System,
            Command::CompleteAi { result: review },
        );
        if round == 0 {
            job = a.state().pending_ai[0].clone();
            assert_eq!(job.prompt_version, CONVERSATION_DIALOGUE_VERSION);
            assert!(a.state().dialogue_source.is_none());
        }
    }
    assert!(
        a.state()
            .dialogue_source
            .as_ref()
            .unwrap()
            .observation
            .contains("conceded")
    );
    a.verify_history().unwrap();
}

#[test]
fn actual_retained_v15_generation_and_review_request_values_remain_unchanged() {
    let report: Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/campaign-dialogue-live-v1.json"
    ))
    .unwrap();
    let mut count = 0;
    for chain in report["chains"].as_array().unwrap() {
        for (index, stage) in chain["stages"].as_array().unwrap().iter().enumerate() {
            let job: AiJob = serde_json::from_value(stage["job"].clone()).unwrap();
            assert!(
                job.observation
                    .dialogue_context
                    .as_ref()
                    .unwrap()
                    .evidence
                    .as_ref()
                    .unwrap()
                    .conversation
                    .is_none()
            );
            let name = format!(
                "{}-{}",
                ["generation", "review", "revision", "revision-review"][index],
                chain["case"].as_str().unwrap()
            );
            let call = report["calls"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["case"] == name)
                .unwrap();
            let model = call["request"]["model"].as_str().unwrap();
            let formatted = if job.kind == JobKind::Dialogue {
                experimental_savant_request(dialogue_request(&job, model))
            } else {
                atomic_review_request(&job, model).unwrap()
            };
            assert_eq!(formatted, call["request"], "Frozen request changed: {name}");
            count += 1;
        }
    }
    assert_eq!(count, 10);
}
