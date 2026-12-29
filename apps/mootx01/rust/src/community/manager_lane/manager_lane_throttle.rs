//! `ManagerLaneThrottle`: the manager lane's failed-attempt throttle.

use std::time::{Duration, SystemTime};

/// The consecutive failure that starts the first lockout; the ones before it lock nothing.
const FREE_FAILURES: u32 = 5;
/// The first lockout, in seconds.
const INITIAL_LOCKOUT_SECONDS: u64 = 30;

/// Failed-attempt throttle shared by setup codes and client proofs.
///
/// The first 4 consecutive failures lock nothing. The 5th starts a 30-second
/// lockout, and each further failure (possible only once a lockout has
/// ended) starts one twice as long as the last, capped at 900 seconds: 30,
/// 60, 120, 240, 480, 900, 900, ... A success resets the count and the
/// lockout length.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct ManagerLaneThrottle {
    consecutive_failures: u32,
    last_lockout_seconds: Option<u64>,
    locked_until: Option<SystemTime>,
}

impl ManagerLaneThrottle {
    /// The longest lockout, in seconds.
    pub(super) const MAX_LOCKOUT_SECONDS: u64 = 900;

    /// The time left in the current lockout, or `None` when not locked.
    pub(super) fn retry_after(&self, now: SystemTime) -> Option<Duration> {
        self.locked_until?.duration_since(now).ok().filter(|left| !left.is_zero())
    }

    pub(super) fn record_failure(&mut self, now: SystemTime) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures < FREE_FAILURES {
            return;
        }
        let lockout = self
            .last_lockout_seconds
            .map_or(INITIAL_LOCKOUT_SECONDS, |last| (last * 2).min(Self::MAX_LOCKOUT_SECONDS));
        self.last_lockout_seconds = Some(lockout);
        self.locked_until = Some(now + Duration::from_secs(lockout));
    }

    pub(super) fn record_success(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)] #[path = "manager_lane_throttle_tests.rs"] mod tests;
