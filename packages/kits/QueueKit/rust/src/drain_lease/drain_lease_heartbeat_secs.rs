// DRAIN_LEASE_HEARTBEAT_SECS: the heartbeat cadence drain loops keep.

/// The recommended heartbeat interval for drain loops. Callers should call
/// `heartbeat` at this cadence (every ~5 s) to stay well inside the TTL.
pub const DRAIN_LEASE_HEARTBEAT_SECS: f64 = 5.0;
