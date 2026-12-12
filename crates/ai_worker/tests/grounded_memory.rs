use ai_worker::{atomic_review_request, dialogue_request, parse_chat_response, review_request};
use game_core::{
    ai::*, dialogue::*, geometry::circle_fixture, memory::RivalMemorySummary, simulation::*,
};
use serde_json::{Value, json};
use state_local::LocalAuthority;
fn complete(a: &mut LocalAuthority, job: &AiJob, output: Value) {
    let response = json!({"model":"mock-contract","usage":{"prompt_tokens":1,"completion_tokens":1},"choices":[{"message":{"content":output.to_string()}}]});
    let result = parse_chat_response(job, response).unwrap();
    a.command(Actor::System, Command::CompleteAi { result })
        .unwrap();
}
#[test]
fn future_rule_survives_both_reviews_revision_and_approved_source() {
    let mut a = LocalAuthority::memory();
    a.command(
        Actor::Player,
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
    )
    .unwrap();
    a.command(
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: GROUNDED_DIALOGUE_VERSION.into(),
        },
    )
    .unwrap();
    let mut job = a.state().pending_ai[0].clone();
    for round in 0..2 {
        assert_eq!(job.prompt_version, GROUNDED_DIALOGUE_VERSION);
        let body = dialogue_request(&job, "mock-contract");
        let c: Value =
            serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(
            c["evidence"]["diameter_brace_rule"]["eligible_arcs_per_diameter"],
            6
        );
        let context = job.observation.dialogue_context.as_ref().unwrap();
        complete(
            &mut a,
            &job,
            json!({"observation":context.facts[0],"lesson":"DiameterBracing","text":"Draw a diameter to support three eligible arcs per endpoint; overlap may not create new supported arcs."}),
        );
        job = a.state().pending_ai[0].clone();
        assert_eq!(job.prompt_version, GROUNDED_REVIEW_VERSION);
        let chat = review_request(&job, "mock-contract");
        let data: Value =
            serde_json::from_str(chat["messages"][1]["content"].as_str().unwrap()).unwrap();
        let atomic = atomic_review_request(&job, "mock-classifier").unwrap();
        assert_eq!(
            data["trusted_sources"]["evidence"],
            atomic["state"]["trusted_sources"]["evidence"]
        );
        assert!(
            atomic["questions"]["rules"]["instructions"]
                .as_str()
                .unwrap()
                .contains("not six new arcs")
        );
        let mut corrupt = job.clone();
        corrupt
            .observation
            .dialogue_context
            .as_mut()
            .unwrap()
            .evidence
            .as_mut()
            .unwrap()
            .diameter_brace_rule = None;
        assert!(atomic_review_request(&corrupt, "mock").is_err());
        let text = job.proposal.as_ref().unwrap().text.clone();
        complete(
            &mut a,
            &job,
            json!({"verdict":if round==0{"Unclear"}else{"Supported"},"claim":text,"assessment":"Synthetic contract plumbing only."}),
        );
        if round == 0 {
            job = a.state().pending_ai[0].clone();
            assert!(a.state().dialogue_source.is_none());
        }
    }
    assert!(a.state().pending_ai.is_empty());
    let source = a.state().dialogue_source.as_ref().unwrap();
    assert_eq!(source.catalog_version, GROUNDED_CATALOG_VERSION);
    assert_eq!(
        source
            .evidence
            .as_ref()
            .unwrap()
            .diameter_brace_rule
            .as_ref()
            .unwrap()
            .eligible_arcs_per_diameter,
        6
    );
    a.verify_history().unwrap();
}
#[test]
fn memory_narration_receives_computed_state_and_cannot_return_replacement_counters() {
    let summary = RivalMemorySummary::from_accepted_events(std::iter::empty::<&Event>());
    let request = ai_worker::memory::memory_request(&summary, "mock-contract");
    let data: Value =
        serde_json::from_str(request["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(data["accepted_memory_summary"], json!(summary));
    let schema = &request["response_format"]["json_schema"]["schema"];
    assert_eq!(schema["required"], json!(["reply"]));
    assert_eq!(schema["properties"].as_object().unwrap().len(), 1);
    let response = |value: Value, finish: &str| json!({"choices":[{"finish_reason":finish,"message":{"content":value.to_string()}}]});
    assert_eq!(
        ai_worker::memory::parse_memory_reply(&response(
            json!({"reply":"Your next circle awaits."}),
            "stop"
        ))
        .unwrap(),
        "Your next circle awaits."
    );
    for value in [
        json!({"reply":"ok","current_encounter":124}),
        json!({"reply":""}),
        json!({"reply":42}),
        json!({"reply":"x".repeat(241)}),
        json!({"reply":"line\nbreak"}),
    ] {
        assert!(ai_worker::memory::parse_memory_reply(&response(value, "stop")).is_err());
    }
    assert!(
        ai_worker::memory::parse_memory_reply(&response(json!({"reply":"ok"}), "length")).is_err()
    );
}
