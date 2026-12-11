//! Print the exact credential-free request body used by the local evaluation.
use ai_worker::{chat_tactic_request, dialogue_request, prompt_json_schema, review_request};
use game_core::ai::{AiJob, JobKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 && !(args.len() == 3 && args[2] == "--json-prompt") {
        return Err("Usage: request_fixture JOB_JSON MODEL [--json-prompt]".into());
    }
    let job: AiJob = serde_json::from_slice(&std::fs::read(&args[0])?)?;
    let body = match job.kind {
        JobKind::Tactic => chat_tactic_request(&job, &args[1]),
        JobKind::Dialogue => dialogue_request(&job, &args[1]),
        JobKind::DialogueReview => review_request(&job, &args[1]),
    };
    let body = if args.len() == 3 {
        prompt_json_schema(body)
    } else {
        body
    };
    println!("{}", serde_json::to_string(&body)?);
    Ok(())
}
