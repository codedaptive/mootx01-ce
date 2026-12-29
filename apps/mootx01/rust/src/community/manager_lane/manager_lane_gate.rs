//! `ManagerLaneGate`: the manager lane's gate. The setup window stores a
//! SCRAM-SHA-256 verifier, the two-step exchange proves the password without
//! sending it, and every later request presents a session token. The gate
//! never sees the password. Nothing here logs or writes a setup code, nonce,
//! proof, key or token; tokens are kept only as their SHA-256.
//!
//! This file holds the gate's constants, state and shared helpers; each verb
//! is an `impl` in its own file: open_setup_window.rs, set_verifier.rs,
//! start_exchange.rs, finish_exchange.rs, authenticate.rs and issue_token.rs.

use super::gate_state::GateState;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::manager_lane_throttle::ManagerLaneThrottle;
use super::manager_lane_verifier_store::ManagerLaneVerifierStore;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// Holds the setup window, the open exchanges, the live tokens and the
/// throttle behind one lock. The lock is never held across a store call: a
/// store load or save runs with it released, as Swift's actor re-enters at
/// its `await`.
pub struct ManagerLaneGate {
    pub(super) store: Arc<dyn ManagerLaneVerifierStore>,
    /// The one PBKDF2 count the gate accepts at setup and advertises.
    pub(super) iterations: u32,
    pub(super) clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
    random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>,
    state: Mutex<GateState>,
}

impl ManagerLaneGate {
    /// An exchange lapses 30 seconds after `start_exchange`.
    pub(super) const EXCHANGE_LIFETIME_SECONDS: u64 = 30;
    /// At most 16 open exchanges; a 17th drops the oldest.
    pub(super) const MAXIMUM_OPEN_EXCHANGES: usize = 16;
    /// A token expires 1800 seconds (30 minutes) after its last use.
    pub(super) const TOKEN_IDLE_SECONDS: u64 = 1800;
    /// A token expires 43,200 seconds (12 hours) after it was issued, however often used.
    pub(super) const TOKEN_LIFETIME_SECONDS: u64 = 43_200;
    /// At most 8 live tokens; a 9th drops the oldest.
    pub(super) const MAXIMUM_LIVE_TOKENS: usize = 8;
    /// The client nonce is base64 of at least 18 bytes.
    pub(super) const CLIENT_NONCE_MINIMUM_BYTES: usize = 18;
    /// The server appends base64 of 18 random bytes to the client nonce.
    pub(super) const SERVER_NONCE_BYTES: usize = 18;
    /// An exchange id is 16 random bytes.
    pub(super) const EXCHANGE_ID_BYTES: usize = 16;
    /// A token is 32 random bytes.
    pub(super) const TOKEN_BYTES: usize = 32;

    /// A gate over `store`. `iterations` is the one PBKDF2 count it accepts
    /// and advertises (`PRODUCTION_ITERATIONS` in production). `random`
    /// returns that many random bytes, or fewer (none included) when
    /// randomness is unavailable; a short draw refuses `Unavailable`.
    /// `os_random_bytes` is a source of that form.
    pub fn new(
        store: Arc<dyn ManagerLaneVerifierStore>,
        iterations: u32,
        clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
        random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>,
    ) -> Self {
        Self { store, iterations, clock, random, state: Mutex::new(GateState::default()) }
    }

    /// The gate's state, locked. A poisoned lock is taken as it is, so a
    /// panic in one caller never makes every later call panic.
    pub(super) fn lock(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Exactly `count` random bytes, or `Unavailable` on a short draw.
    pub(super) fn draw(&self, count: usize) -> Result<Vec<u8>, ManagerLaneRefusal> {
        let mut bytes = (self.random)(count);
        if bytes.len() < count {
            return Err(ManagerLaneRefusal::Unavailable);
        }
        bytes.truncate(count);
        Ok(bytes)
    }

    /// `Throttled` with the ceiling of the seconds left, at least 1 and at
    /// most 900, while `throttle` is locked out.
    pub(super) fn refuse_if_throttled(throttle: &ManagerLaneThrottle, now: SystemTime) -> Result<(), ManagerLaneRefusal> {
        let Some(left) = throttle.retry_after(now) else { return Ok(()) };
        let seconds = left.as_secs() + u64::from(left.subsec_nanos() > 0);
        Err(ManagerLaneRefusal::Throttled {
            retry_after_seconds: seconds.clamp(1, ManagerLaneThrottle::MAX_LOCKOUT_SECONDS),
        })
    }
}

/// Shows the iteration count only: the state holds a setup code, nonces and token hashes.
impl fmt::Debug for ManagerLaneGate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ManagerLaneGate").field("iterations", &self.iterations).finish_non_exhaustive()
    }
}

#[cfg(test)] #[path = "manager_lane_gate_tests.rs"] mod tests;
