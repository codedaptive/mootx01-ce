//! `wall_now_epoch_secs`: the dream runner's wall-clock helper.

use std::time::{SystemTime, UNIX_EPOCH};

/// Returns the current epoch seconds from `SystemTime`, or 0.0 if the clock is
/// before the epoch. Re-exported as `aria_mcp::dream_runner::wall_now_epoch_secs`.
/// The dream command reads it once at its boundary for the cycle instant, then
/// threads that value through the cycle calls deterministically (see
/// `run_one_dreaming_cycle_with_after_open`'s Determinism section). It is also
/// read by the dream command for its lease heartbeat, by the drain command for
/// its pass and retrain instants, and inside the kit by `pay_model_batches` for
/// the lattice batch instant and the fact-extraction status line.
pub fn wall_now_epoch_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
