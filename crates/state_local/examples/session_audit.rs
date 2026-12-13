//! Read-only complete command/event evidence for native integration sessions.
use state_local::LocalAuthority;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return Err("Usage: session_audit HISTORY_PATH (close the game first)".into());
    }
    let authority = LocalAuthority::open_existing(&args[0])?;
    authority.verify_history()?;
    println!(
        "{}",
        serde_json::to_string(&serde_json::json!({
            "full_replay_matches":true,
            "stream_id":authority.stream_id(),
            "batches":authority.batches(),
            "state":authority.state(),
        }))?
    );
    Ok(())
}
