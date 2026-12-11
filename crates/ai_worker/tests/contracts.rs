use ai_worker::{choice_request, dialogue_request, parse_response};
use game_core::{ai::*, simulation::*};
use serde_json::json;

fn job(kind: JobKind) -> AiJob {
    AiJob {
        id: 12,
        kind,
        prompt_version: PROMPT_VERSION.into(),
        observation: State::default().rival_observation(),
    }
}

#[test]
fn typed_choice_contract_matches_documented_response() {
    let job = job(JobKind::Tactic);
    let response = json!({"model":"jev-fixture", "answers":{"tactic":{"type":"choice", "choice":"PressureBrace", "confidence":0.4,
        "probabilities":{"ProbeWeakArc":0.2,"PressureBrace":0.6,"SendChalkling":0.2}}}, "usage":{"input_tokens":130,"output_tokens":20}});
    let result = parse_response(&job, response.clone()).unwrap();
    assert_eq!(
        result.output,
        ModelOutput::Tactic {
            tactic: Tactic::PressureBrace
        }
    );
    assert!(result.valid_for(&job));
    assert_eq!(result.response_hash.len(), 64);
    let mut malformed = response.clone();
    malformed["answers"]["tactic"]["choice"] = json!("DestroyInventory");
    assert!(parse_response(&job, malformed).is_err());
    let mut probabilities = response;
    probabilities["answers"]["tactic"]["probabilities"]["ProbeWeakArc"] = json!(1.8);
    assert!(parse_response(&job, probabilities).is_err());
}

#[test]
fn choice_options_and_probability_validation_follow_current_legal_actions() {
    let mut job = job(JobKind::Tactic);
    job.observation.legal_tactics = vec![Tactic::ProbeWeakArc, Tactic::PressureBrace];
    let request = choice_request(&job, "jev-fixture");
    assert!(
        request["questions"]["tactic"]["criteria"]
            .get("SendChalkling")
            .is_none()
    );
    let response = json!({"model":"jev-fixture", "answers":{"tactic":{"type":"choice", "choice":"ProbeWeakArc", "confidence":0.5,
        "probabilities":{"ProbeWeakArc":0.75,"PressureBrace":0.25}}}, "usage":{"input_tokens":100,"output_tokens":10}});
    assert!(parse_response(&job, response).is_ok());
}

#[test]
fn dialogue_is_bounded_and_never_interpreted_as_a_tool_call() {
    let job = job(JobKind::Dialogue);
    let response = json!({"model":"llm-fixture", "choices":[{"message":{"content":"Draw your circle carefully; we have not fought yet."}}],
        "usage":{"prompt_tokens":100,"completion_tokens":12}});
    let result = parse_response(&job, response.clone()).unwrap();
    assert!(matches!(result.output, ModelOutput::Dialogue { .. }));
    let mut oversized = response;
    oversized["choices"][0]["message"]["content"] = json!("x".repeat(601));
    assert!(parse_response(&job, oversized).is_err());
    assert!(parse_response(&job, json!({"model":"llm-fixture","choices":[{"message":{"tool_calls":[{"name":"give_reward"}]}}]})).is_err());
}

#[test]
fn prompts_exclude_private_inventory_and_keys() {
    let job = job(JobKind::Tactic);
    let request = choice_request(&job, "jev-pinned");
    assert_eq!(request["questions"]["tactic"]["type"], "choice");
    assert_eq!(
        request["questions"]["tactic"]["criteria"]
            .as_object()
            .unwrap()
            .len(),
        3
    );
    let serialized = serde_json::to_string(&request).unwrap();
    assert!(!serialized.contains("20000"));
    assert!(!serialized.contains("API_KEY"));
    assert!(dialogue_request(&job, "llm-pinned")["messages"].is_array());
}
