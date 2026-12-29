//! `LiveToken`: a session token the gate issued, kept as its SHA-256.

use super::manager_lane_gate::ManagerLaneGate;
use std::time::{Duration, SystemTime};

/// The token itself is never kept; the type has no Debug.
pub(super) struct LiveToken {
    /// SHA-256 of the token's UTF-8.
    pub(super) hash: [u8; 32],
    pub(super) issued_at: SystemTime,
    pub(super) last_used: SystemTime,
}

impl LiveToken {
    /// Used within `TOKEN_IDLE_SECONDS` and issued within
    /// `TOKEN_LIFETIME_SECONDS` of `now`, both bounds included. A `now`
    /// earlier than either instant (the clock moved back) counts as within.
    pub(super) fn is_live(&self, now: SystemTime) -> bool {
        let within = |since: SystemTime, seconds: u64| {
            now.duration_since(since).map_or(true, |elapsed| elapsed <= Duration::from_secs(seconds))
        };
        within(self.last_used, ManagerLaneGate::TOKEN_IDLE_SECONDS)
            && within(self.issued_at, ManagerLaneGate::TOKEN_LIFETIME_SECONDS)
    }
}

#[cfg(test)] #[path = "live_token_tests.rs"] mod tests;
