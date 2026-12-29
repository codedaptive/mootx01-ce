//! commands/drain/run.rs — `run`, the `mootx01 drain` entry point: the session
//! detach, then `run_with`.

use std::process::ExitCode;

use super::run_with;

pub fn run(db: Option<String>) -> ExitCode {
    // Own session: a process-group kill aimed at the script that ran this
    // finisher does not reach it mid-batch.
    #[cfg(unix)]
    // SAFETY: setsid is a plain libc syscall with no aliasing concerns.
    unsafe {
        libc::setsid();
    }
    run_with(db, None, None)
}
