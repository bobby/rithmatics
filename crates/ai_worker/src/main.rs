use ai_worker::{
    HttpProvider,
    spool::{Limits, Spool},
};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--managed") {
        if args.len() != 5 {
            return Err("Usage: ai_worker --managed SPOOL CONFIG STATUS PARENT_PID".into());
        }
        return ai_worker::managed::run(&args[1], &args[2], &args[3], args[4].parse()?);
    }
    if args.len() != 2 || !matches!(args[0].as_str(), "--once" | "--watch") {
        return Err("Usage: ai_worker --once|--watch SPOOL_DIRECTORY. Requires explicit provider environment; max 24 calls/spool and 2 attempts/job.".into());
    }
    let provider = HttpProvider::from_env()?;
    let mut spool = Spool::open(&args[1], Limits::default())?;
    let started = Instant::now();
    loop {
        let exhausted = spool.run_pass(&provider)?;
        if args[0] == "--once" || exhausted || started.elapsed() > Duration::from_secs(3600) {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}
