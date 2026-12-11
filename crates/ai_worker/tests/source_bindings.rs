use ai_worker::{dialogue_request, parse_chat_response, review_request};
use game_core::{
    Vec2, ai::*, binding::BindingPattern, chalkling::ScoutSketch, dialogue::*,
    geometry::circle_fixture, simulation::*,
};
use serde_json::{Value, json};

fn run(state: &mut State, actor: Actor, command: Command) {
    let events = state
        .decide(&Request {
            id: state.revision + 1,
            expected_revision: state.revision,
            actor,
            command,
        })
        .unwrap();
    for event in events {
        state.apply(&event);
    }
}
#[test]
fn source_catalogue_roundtrips_through_real_generation_and_review_formatters_without_provider_io() {
    let mut state = State::default();
    run(
        &mut state,
        Actor::Player,
        Command::SelectBindingPatternV1 {
            pattern: Some(BindingPattern::Four),
        },
    );
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.0),
        },
    );
    let sketch = ScoutSketch::diamond(PLAYER_CENTER + Vec2::X * 0.4);
    run(
        &mut state,
        Actor::Player,
        Command::Draw {
            tool: Tool::Chalkling,
            points: sketch.outline.iter().map(|p| sketch.center + *p).collect(),
        },
    );
    run(
        &mut state,
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: CURRENT_REVIEWED_DIALOGUE_VERSION.into(),
        },
    );
    let job = state.pending_ai[0].clone();
    let ctx = job.observation.dialogue_context.as_ref().unwrap();
    let body = dialogue_request(&job, "local-contract-fixture");
    assert!(
        body["response_format"]["json_schema"]["schema"]["properties"]["lesson"]["enum"]
            .as_array()
            .unwrap()
            .contains(&json!("BindSourceGuard"))
    );
    let text = "Tether an unbound scout to a legal bind point; do not draw the guide diameters.";
    let response = json!({"model":"synthetic-contract","usage":{"prompt_tokens":10,"completion_tokens":10},"choices":[{"message":{"content":json!({"observation":ctx.facts.last().unwrap(),"lesson":"BindSourceGuard","text":text}).to_string()}}]});
    let result = parse_chat_response(&job, response).unwrap();
    assert!(result.valid_for(&job));
    run(&mut state, Actor::System, Command::CompleteAi { result });
    let review = state.pending_ai[0].clone();
    let request = review_request(&review, "local-contract-fixture");
    let trusted: Value =
        serde_json::from_str(request["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        trusted["context"]["catalog_version"],
        BINDING_REVIEW_CATALOG_VERSION
    );
    let result=parse_chat_response(&review,json!({"model":"synthetic-review","usage":{"prompt_tokens":10,"completion_tokens":10},"choices":[{"message":{"content":json!({"verdict":"Supported","claim":text,"assessment":"The selected binding rule supports this instruction."}).to_string()}}]})).unwrap();
    run(&mut state, Actor::System, Command::CompleteAi { result });
    assert_eq!(
        state.dialogue_source.unwrap().lesson.id,
        LessonId::BindSourceGuard
    );
}
