// DRAIN_LEASE_TTL_SECS: how long a lease heartbeat stays fresh.

/// The lease is fresh while its heartbeat is within this many seconds of `now`.
pub const DRAIN_LEASE_TTL_SECS: f64 = 15.0;
