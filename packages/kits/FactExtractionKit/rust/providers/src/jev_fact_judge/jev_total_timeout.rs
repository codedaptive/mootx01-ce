//! The whole Jev request's deadline.
use std::time::Duration;

/// The whole request's deadline: 30 s from the start of the lookup, three
/// times the per-step timeout, as Swift's resource limit. A server
/// that trickles bytes, or a lookup that hangs, ends there as `Timeout`.
pub const JEV_TOTAL_TIMEOUT: Duration = Duration::from_secs(30);
