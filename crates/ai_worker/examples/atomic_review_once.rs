//! Research-only single physical attempt; the coordinator owns the global allowance.
use ai_worker::{
    HttpProvider,
    spool::{Limits, Spool},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 1 {
        return Err("Usage: atomic_review_once ISOLATED_SPOOL".into());
    }
    let provider = HttpProvider::from_env()?;
    let mut spool = Spool::open(
        &args[0],
        Limits {
            calls: 1,
            attempts_per_job: 1,
        },
    )?;
    spool.run_pass(&provider)?;
    Ok(())
}
