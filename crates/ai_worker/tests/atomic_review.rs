use ai_worker::{atomic_review_request, parse_atomic_review_response};
use game_core::{ai::*, dialogue::LessonId, simulation::State};
use serde_json::{Value, json};

fn job() -> AiJob {
    AiJob {
        id: 2,
        kind: JobKind::DialogueReview,
        prompt_version: CURRENT_DIALOGUE_REVIEW_VERSION.into(),
        scheduled_tick: None,
        observation: {
            let mut observed = State::default().rival_observation();
            observed.dialogue_context = Some(State::default().reviewed_dialogue_context());
            observed
        },
        proposal: Some(Box::new(DialogueProposal {
            generation_job_id: 1,
            observation: "You have no active circle.".into(),
            lesson: LessonId::DrawCircle,
            text: "Draw a closed freehand circle.".into(),
            revision: 0,
        })),
        revision: None,
    }
}
fn response() -> Value {
    json!({"model":"jev-contract-fixture","answers":{"facts":{"type":"noul","noul":0.95},"rules":{"type":"noul","noul":0.96},"roles":{"type":"noul","noul":0.97},"lesson":{"type":"noul","noul":0.98}},"usage":{"input_tokens":100,"output_tokens":20}})
}

#[test]
fn batched_questions_keep_independent_judgments_and_proposal_roles_explicit() {
    let request = atomic_review_request(&job(), "fixture").unwrap();
    assert_eq!(request["questions"].as_object().unwrap().len(), 4);
    for name in ["facts", "rules", "roles", "lesson"] {
        assert_eq!(request["questions"][name]["type"], "noul");
        assert!(
            request["questions"][name]["instructions"]
                .as_str()
                .unwrap()
                .contains("proposal.text")
        );
    }
    assert!(request["state"]["trusted_sources"]["current_rival_weak_arc"].is_null());
    assert_eq!(request["state"]["policy"], ATOMIC_REVIEW_POLICY);
    let parsed = parse_atomic_review_response(&job(), response()).unwrap();
    assert_eq!(
        parsed.output.review_verdict(),
        Some(ReviewVerdict::Supported)
    );
    assert!(parsed.review_judgments.is_some());
    assert_eq!(parsed.review_judgments.unwrap().facts, 0.95);
}

#[test]
fn malformed_or_partial_probability_sets_never_become_supported() {
    for value in [json!(-0.1), json!(1.1), json!("0.95"), Value::Null] {
        let mut raw = response();
        raw["answers"]["rules"]["noul"] = value;
        assert!(parse_atomic_review_response(&job(), raw).is_err());
    }
    for name in ["facts", "rules", "roles", "lesson"] {
        let mut raw = response();
        raw["answers"].as_object_mut().unwrap().remove(name);
        assert!(parse_atomic_review_response(&job(), raw).is_err());
    }
    let mut raw = response();
    raw["answers"]["extra"] = json!({"type":"noul","noul":1});
    assert!(parse_atomic_review_response(&job(), raw).is_err());
    let mut raw = response();
    raw["answers"]["roles"]["type"] = json!("choice");
    assert!(parse_atomic_review_response(&job(), raw).is_err());
    let mut invalid = job();
    invalid.proposal.as_mut().unwrap().revision = 2;
    assert!(atomic_review_request(&invalid, "fixture").is_err());
    invalid = job();
    invalid.proposal.as_mut().unwrap().text = "x".repeat(241);
    assert!(atomic_review_request(&invalid, "fixture").is_err());
    let mut legacy = job();
    legacy.prompt_version = DIALOGUE_REVIEW_VERSION.into();
    assert!(atomic_review_request(&legacy, "fixture").is_err());
}

#[test]
fn core_checks_thresholds_and_rejects_a_forged_composed_verdict() {
    let mut parsed = parse_atomic_review_response(&job(), response()).unwrap();
    parsed.review_judgments.as_mut().unwrap().rules = 0.05;
    assert!(!parsed.valid_for(&job()));
    for (p, verdict) in [
        (0.9, ReviewVerdict::Supported),
        (0.899, ReviewVerdict::Unclear),
        (0.1, ReviewVerdict::UnsupportedRule),
    ] {
        let mut raw = response();
        raw["answers"]["rules"]["noul"] = json!(p);
        let parsed = parse_atomic_review_response(&job(), raw).unwrap();
        assert_eq!(parsed.output.review_verdict(), Some(verdict));
        assert!(parsed.valid_for(&job()));
    }
    let mut scores = ReviewJudgments {
        policy: ATOMIC_REVIEW_POLICY.into(),
        facts: 1.0,
        rules: f64::NAN,
        roles: 1.0,
        lesson: 1.0,
    };
    assert!(scores.verdict().is_none());
    scores.rules = 1.0;
    scores.policy = "unknown".into();
    assert!(scores.verdict().is_none());
}

#[test]
fn recorded_live_jev_requests_and_probability_evidence_remain_valid_and_replayable() {
    let artifact: Value = serde_json::from_str(include_str!(
        "../../../fixtures/ai/jev-atomic-positive-v1.json"
    ))
    .unwrap();
    for case in artifact["cases"].as_array().unwrap() {
        let job: AiJob = serde_json::from_value(case["job"].clone()).unwrap();
        let result: ModelResult = serde_json::from_value(case["result"].clone()).unwrap();
        assert_eq!(
            atomic_review_request(&job, artifact["model"].as_str().unwrap()).unwrap(),
            case["request"]
        );
        assert!(result.valid_for(&job));
        let restored: ModelResult =
            serde_json::from_slice(&serde_json::to_vec(&result).unwrap()).unwrap();
        assert_eq!(restored, result);
        assert!(restored.valid_for(&job));
    }
}
