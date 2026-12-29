//! commands/unlock/run_lock.rs — `run_lock`, the `mootx01 lock` entry point.

use crate::core::unlock_authority;

/// Run `mootx01 lock`.
///
/// Clears all sensitivity grants immediately. No authentication is required.
///
/// Returns the exit code: 0 on success, non-zero on failure.
pub fn run_lock() -> i32 {
    match unlock_authority::lock_all() {
        unlock_authority::LockOutcome::Locked => {
            println!("mootx01 lock: all sensitivity grants revoked.");
            0
        }
        unlock_authority::LockOutcome::DaemonError(msg) => {
            eprintln!("mootx01 lock: daemon error — {}.", msg);
            eprintln!("Ensure `mootx01 serve --http auto` is running.");
            1
        }
        unlock_authority::LockOutcome::IoError(msg) => {
            eprintln!("mootx01 lock: I/O error — {}.", msg);
            1
        }
    }
}
