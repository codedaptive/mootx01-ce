// entered_holding.rs: `entered_holding`, whether a drain pass granted the lease is entering the
// holding state.

use super::*;

/// Whether a drain pass that has just been granted the lease is ENTERING the
/// holding state, so it must reclaim the stream's stale "cur" jobs first.
///
/// Entering means `held_lease_at` is `None` (the loop's first pass, or a standby
/// that just took over) or older than the lease TTL (our own hold lapsed, so
/// another process may have held the lease in between). A granted
/// `try_acquire` proves no other drainer holds a fresh lease, so every "cur"
/// row for the stream belongs to a holder that is gone; at the start of a pass
/// none of OUR claims are in flight, so the sweep cannot touch live work.
/// Re-entry matters because a peer that held the lease while we stood by may
/// have claimed jobs and been killed before we took over.
pub(crate) fn entered_holding(held_lease_at: Option<f64>, now: f64) -> bool {
    held_lease_at.map_or(true, |held| now - held > DRAIN_LEASE_TTL_SECS)
}
