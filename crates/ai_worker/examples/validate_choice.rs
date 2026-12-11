//! Offline validation for measured provider responses. No network or credentials.
use game_core::ai::{AiJob, JobKind, ModelOutput};
use serde_json::{Value, json};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let chat = args.first().is_some_and(|arg| arg == "--chat");
    if chat {
        args.remove(0);
    }
    if !(args.len() == 2 || (!chat && args.len() == 3)) {
        return Err(
            "Usage: validate_choice [--chat] JOB_JSON RESPONSE_JSON [BATCH_QUESTION_ID]".into(),
        );
    }
    let job: AiJob = serde_json::from_slice(&std::fs::read(&args[0])?)?;
    if job.kind != JobKind::Tactic {
        return Err("Expected tactical job".into());
    }
    let mut response: Value = serde_json::from_slice(&std::fs::read(&args[1])?)?;
    if let Some(key) = args.get(2) {
        response["answers"] = json!({"tactic":response["answers"][key].clone()});
    }
    let result = if chat {
        ai_worker::parse_chat_response(&job, response)?
    } else {
        ai_worker::parse_response(&job, response)?
    };
    if args.len() == 3 {
        let ModelOutput::Tactic { tactic } = result.output else {
            return Err("Expected tactic".into());
        };
        // No per-job ModelResult or duplicated batch token accounting is emitted.
        println!("{}", serde_json::to_string(&tactic)?);
    } else {
        println!("{}", serde_json::to_string(&result)?);
    }
    Ok(())
}
