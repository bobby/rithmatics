//! Explicit full command audit; optional checkpointing never invokes a provider.
use state_local::LocalAuthority;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(args.len() == 1 || (args.len() == 2 && args[1] == "--checkpoint")) {
        return Err(
            "Usage: journal_audit HISTORY_PATH [--checkpoint] (close the game first)".into(),
        );
    }
    let mut authority = LocalAuthority::open_existing(&args[0])?;
    authority.verify_history()?;
    let before = authority.recovery_info().clone();
    if args.len() == 2 {
        authority.checkpoint()?;
        let state = authority.state().clone();
        drop(authority);
        authority = LocalAuthority::open_existing(&args[0])?;
        if authority.state() != &state {
            return Err("Checkpoint restart changed state.".into());
        }
        authority.verify_history()?;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "stream_id":authority.stream_id(), "batches":authority.batches().len(),
            "event_sequence":authority.state().revision, "logical_tick":authority.state().tick,
        "checkpoint":authority.checkpoint_cursor(), "before_recovery":before,
        "recovery":authority.recovery_info(),
            "full_replay_matches":true,
        }))?
    );
    Ok(())
}
