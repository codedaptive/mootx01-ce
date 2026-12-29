//! moot-mgr's client for the daemon's manager lane (S-522, S-527; MOOT_MGR_SPEC §17.1), the
//! Rust twin of the Swift `ManagerLaneClient`. Every setup and connect is a SCRAM-SHA-256
//! exchange: the daemon proves its verifier with its server signature before moot-mgr uses
//! the session or sends any call, and the password never crosses the lane. A status pings
//! with the held session token, only on the port whose exchange verified it, and runs the
//! exchange when it holds none or the ping answers `token_invalid` (S-573). moot-mgr holds
//! the derived keys and the current verified session token, bound to its port, in memory
//! for its run, never the password; a fresh client holds nothing. The verbs, status, checks,
//! exchange steps and held state are in the `manager_lane_client_*.rs` files beside this one.

use std::fmt;
use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::manager_lane_client_state::LaneClientState;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_stop_latch::StopLatch;
use super::manager_lane_transport::ManagerLaneTransport;
use super::scram_constants::KEY_BYTE_COUNT;

/// The lane's port, or None when no lane is published. Read on each action that reaches
/// the lane.
type PortReader = Box<dyn Fn() -> Option<u16> + Send + Sync>;
/// PBKDF2-HMAC-SHA256 of (normalized password, salt, iterations); production uses
/// SubstrateKernel's (`derive_salted_password`).
type DeriveSaltedPassword = Box<dyn Fn(&str, &[u8], u32) -> Option<[u8; KEY_BYTE_COUNT]> + Send + Sync>;
/// `count` random bytes, for nonces and the setup salt.
type RandomBytes = Box<dyn Fn(usize) -> Vec<u8> + Send + Sync>;

/// The manager-lane client. Callers see only `set_up`, `connect` (and
/// `set_up_check`, `connect_check` and `user_check`, the user's verbs as checks, and `check`,
/// the keep-alive's automatic check) and their outcomes, and `user_verbs_begun`. `status` is module-private, reached through `check` and
/// `user_check`. At most one
/// exchange per action. Checks and user verbs hold the lane mutex across their requests, so
/// their exchanges never overlap; `status`, which only the module's unit tests call, does not. The state is locked to read or
/// write it and across the port-file read (a read and its epoch update are one step, as in
/// Swift's actor), never across a lane request or the PBKDF2 derive.
/// A port read that differs from the last clears the token and starts a new port epoch; an action
/// whose epoch has moved stores no token and clears or drops nothing.
pub struct ManagerLaneClient {
    port_reader: PortReader,
    pub(super) transport: Box<dyn ManagerLaneTransport>,
    pub(super) derive_salted_password: DeriveSaltedPassword,
    pub(super) random_bytes: RandomBytes,
    state: Mutex<LaneClientState>,
    /// The lane mutex: held across each check's and user verb's lane requests, so no two
    /// exchanges overlap; it guards the stop latch (`manager_lane_client_on_lane.rs`).
    pub(super) lane: Mutex<Option<StopLatch>>,
    /// User verbs begun, counted before each waits for the lane mutex.
    pub(super) user_tickets: AtomicU64,
}

impl ManagerLaneClient {
    pub fn new(
        port_reader: PortReader,
        transport: Box<dyn ManagerLaneTransport>,
        derive_salted_password: DeriveSaltedPassword,
        random_bytes: RandomBytes,
    ) -> Self {
        let (state, lane, user_tickets) = (Mutex::default(), Mutex::default(), AtomicU64::new(0));
        ManagerLaneClient { port_reader, transport, derive_salted_password, random_bytes, state, lane, user_tickets }
    }

    /// A `set_up` or `connect` failure: one that drops the credential drops whatever
    /// credential and token are held; every other failure keeps both. `status` applies its
    /// own rule.
    pub(super) fn failed(&self, error: ManagerLaneError) -> ManagerLaneOutcome {
        if error.drops_credential() {
            self.lock().drop_all();
        }
        ManagerLaneOutcome::Failed(error)
    }

    /// Read the lane's port and return it with the epoch the action works in. A read that
    /// differs from the last one clears the token and starts a new epoch, before a missing
    /// port fails.
    pub(super) fn lane_port(&self) -> Result<(u16, u64), ManagerLaneError> {
        let mut state = self.lock();
        let read = (self.port_reader)();
        let epoch = state.note_port(read);
        read.map(|port| (port, epoch)).ok_or(ManagerLaneError::LaneNotRunning)
    }

    /// The state, recovered if a holder panicked: every field is replaced whole.
    pub(super) fn lock(&self) -> MutexGuard<'_, LaneClientState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for ManagerLaneClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ManagerLaneClient(<redacted>)")
    }
}

