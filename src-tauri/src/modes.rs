//! Command-line modes of the app's own program (run instead of the window).

use crate::{plan, pty, signals, usage};

/// Runs the status line mode (see `usage::cli`) when 2O was started for it.
pub fn statusline_main() -> bool {
    let args: Vec<String> = std::env::args().collect();
    let session = std::env::var(pty::SESSION_ENV).ok();
    usage::cli::run(
        &args,
        session,
        &mut std::io::stdin(),
        &mut std::io::stdout(),
        pty::now_ms(),
    )
}

/// `--check-plan` mode (see `plan::check_cli`); Some(exit code) when it ran.
pub fn check_plan_main() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    plan::check_cli::run(&args, &mut std::io::stdout())
}

/// Runs the hook signal mode (see `signals::cli`) when 2O was started for it.
pub fn signal_main() -> bool {
    let args: Vec<String> = std::env::args().collect();
    let session = std::env::var(pty::SESSION_ENV).ok();
    signals::cli::run(&args, session, &mut std::io::stdin(), pty::now_ms())
}
