//! Build an offline semantic-classifier benchmark job from a recorded dialogue case.
use game_core::ai::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("Usage: review_fixture CASE_REPORT_JSON")?;
    let case: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let original: AiJob = serde_json::from_value(case["job"].clone())?;
    let result: ModelResult = serde_json::from_value(case["result"].clone())?;
    let ModelOutput::GuidedDialogue {
        observation,
        lesson,
        text,
    } = result.output
    else {
        return Err("Expected recorded guided dialogue".into());
    };
    let mut observed = original.observation;
    observed.dialogue_context = Some(
        observed
            .dialogue_context
            .ok_or("Missing context")?
            .with_review_rules(),
    );
    let job = AiJob {
        id: original.id + 1_000_000,
        kind: JobKind::DialogueReview,
        prompt_version: if std::env::args().nth(2).as_deref() == Some("perspective") {
            PERSPECTIVE_REVIEW_VERSION
        } else if std::env::args().nth(2).as_deref() == Some("focused") {
            FOCUSED_DIALOGUE_REVIEW_VERSION
        } else {
            CURRENT_DIALOGUE_REVIEW_VERSION
        }
        .into(),
        scheduled_tick: None,
        observation: observed,
        proposal: Some(Box::new(DialogueProposal {
            generation_job_id: original.id,
            observation,
            lesson,
            text,
            revision: 0,
        })),
        revision: None,
    };
    println!("{}", serde_json::to_string(&job)?);
    Ok(())
}
