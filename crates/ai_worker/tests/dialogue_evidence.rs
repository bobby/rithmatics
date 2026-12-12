use ai_worker::{
    atomic_review_request, dialogue_request, parse_atomic_review_response, parse_chat_response,
    review_request,
};
use game_core::{Vec2, ai::*, dialogue::*, geometry::circle_fixture, simulation::*};
use serde_json::{Value, json};
use state_local::LocalAuthority;

#[test]
fn both_review_transports_receive_the_same_owned_evidence_and_core_accepts_its_source() {
    let mut a = LocalAuthority::memory();
    for command in [
        Command::Draw {
            tool: Tool::CircleSimpleV1,
            points: circle_fixture(PLAYER_CENTER, 0.32, 0.06),
        },
        Command::Draw {
            tool: Tool::Brace,
            points: vec![
                PLAYER_CENTER - Vec2::Y * 0.32,
                PLAYER_CENTER + Vec2::Y * 0.32,
            ],
        },
    ] {
        a.command(Actor::Player, command).unwrap();
    }
    a.command(
        Actor::System,
        Command::QueueAiVersioned {
            kind: JobKind::Dialogue,
            prompt_version: EVIDENCE_DIALOGUE_VERSION.into(),
        },
    )
    .unwrap();
    let job = a.state().pending_ai[0].clone();
    let body = dialogue_request(&job, "synthetic-contract");
    let c: Value = serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(c["evidence"]["player_progression"]["owner"], "Player");
    assert_eq!(
        c["evidence"]["player_progression"]["diameter_bracing"],
        "UnrestrictedLegacy"
    );
    assert_eq!(
        c["evidence"]["player_circle"]["supported_arc_ids"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    let context = job.observation.dialogue_context.as_ref().unwrap();
    let text = "Draw a straight diameter through the center to support its endpoint arcs.";
    let output = json!({"observation":context.facts[0],"lesson":"DiameterBracing","text":text});
    let result=parse_chat_response(&job,json!({"model":"synthetic-contract","usage":{"prompt_tokens":1,"completion_tokens":1},"choices":[{"message":{"content":output.to_string()}}]})).unwrap();
    a.command(Actor::System, Command::CompleteAi { result })
        .unwrap();
    let review = a.state().pending_ai[0].clone();
    assert_eq!(review.prompt_version, EVIDENCE_REVIEW_VERSION);
    let chat = review_request(&review, "synthetic-review");
    let data: Value =
        serde_json::from_str(chat["messages"][1]["content"].as_str().unwrap()).unwrap();
    let atomic = atomic_review_request(&review, "synthetic-classifier").unwrap();
    assert_eq!(
        data["trusted_sources"]["evidence"],
        atomic["state"]["trusted_sources"]["evidence"]
    );
    assert_eq!(
        atomic["state"]["trusted_sources"]["speech_perspective"]["first_person"],
        "Rival"
    );
    let result=parse_atomic_review_response(&review,json!({"model":"synthetic-classifier","usage":{"input_tokens":1,"output_tokens":0},"answers":{
        "facts":{"type":"noul","noul":1},"rules":{"type":"noul","noul":1},"roles":{"type":"noul","noul":1},"lesson":{"type":"noul","noul":1}}})).unwrap();
    a.command(Actor::System, Command::CompleteAi { result })
        .unwrap();
    assert_eq!(
        a.state().dialogue_source.as_ref().unwrap().catalog_version,
        EVIDENCE_CATALOG_VERSION
    );
    assert_eq!(
        a.state()
            .dialogue_source
            .as_ref()
            .unwrap()
            .evidence
            .as_ref(),
        context.evidence.as_ref()
    );
    a.verify_history().unwrap();
}
