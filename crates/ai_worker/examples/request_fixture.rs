//! Print the exact credential-free request body used by the local evaluation.
use ai_worker::{chat_tactic_request, dialogue_request, prompt_json_schema, review_request};
use game_core::ai::{AiJob, JobKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2
        && !(args.len() == 3
            && ["--json-prompt", "--typesafe-review", "--typesafe-tactic"]
                .contains(&args[2].as_str()))
    {
        return Err(
            "Usage: request_fixture JOB_JSON MODEL [--json-prompt|--typesafe-review|--typesafe-tactic]".into(),
        );
    }
    let job: AiJob = serde_json::from_slice(&std::fs::read(&args[0])?)?;
    if (args.get(2).map(String::as_str) == Some("--typesafe-tactic") && job.kind != JobKind::Tactic)
        || (args.get(2).map(String::as_str) == Some("--typesafe-review")
            && job.kind != JobKind::DialogueReview)
    {
        return Err("Provider fixture flag does not match job kind".into());
    }
    let body = match job.kind {
        JobKind::Tactic if args.get(2).map(String::as_str) == Some("--typesafe-tactic") => {
            ai_worker::choice_request(&job, &args[1])
        }
        JobKind::Tactic => chat_tactic_request(&job, &args[1]),
        JobKind::Dialogue => dialogue_request(&job, &args[1]),
        JobKind::DialogueReview if args.get(2).map(String::as_str) == Some("--typesafe-review") => {
            ai_worker::atomic_review_request(&job, &args[1])?
        }
        JobKind::DialogueReview => review_request(&job, &args[1]),
    };
    let body = if args.get(2).map(String::as_str) == Some("--json-prompt") {
        prompt_json_schema(body)
    } else {
        body
    };
    println!("{}", serde_json::to_string(&body)?);
    Ok(())
}
