//! moot-mgr's automatic manager-lane check (S-555; MOOT_MGR_SPEC §17 feature 1), the Rust
//! twin of the Swift `ManagerLaneKeepAlive`. It runs in moot-mgr's server, so the page holds
//! no control token. Each check is the lane client's `check()`: a ping with the held token
//! from a verified exchange, and a new exchange only when there is none or the daemon
//! answers `token_invalid` (S-573). The policy reads the step a check failed at, so a
//! listener that has not proved itself gets one proof. The user's lane verbs feed their
//! checks in through `record_user_check`, which replaces the cached status and re-arms the
//! loop by the same policy. The loop is in `manager_lane_keep_alive_run.rs`, the production
//! seams in `manager_lane_keep_alive_production.rs`.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::SystemTime;

pub use super::keep_alive_cancel::KeepAliveCancel;
pub use super::keep_alive_sleeper::KeepAliveSleeper;
use super::manager_lane_keep_alive_policy::ManagerLaneKeepAlivePolicy;
use super::manager_lane_keep_alive_status::ManagerLaneKeepAliveStatus;
use super::manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;
use super::manager_lane_check::ManagerLaneCheck;

/// One lane check (production: the lane client's `check()`).
type Check = Box<dyn Fn() -> ManagerLaneCheck + Send + Sync>;
/// Stamps each outcome.
type Clock = Box<dyn Fn() -> SystemTime + Send + Sync>;
/// Runs one loop off the caller's thread (production: a named std thread).
type Spawner = Box<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

/// The keep-alive loop and its cached status. At most one loop is uncancelled; a cancelled
/// loop finishes its in-flight check and ends.
pub struct ManagerLaneKeepAlive {
    pub(super) check: Check,
    pub(super) sleeper: Box<dyn KeepAliveSleeper>,
    clock: Clock,
    pub(super) spawner: Spawner,
    state: Mutex<KeepAliveState>,
    /// Itself, so a launched loop can hold the keep-alive it runs on.
    pub(super) this: Weak<ManagerLaneKeepAlive>,
}

pub(super) struct KeepAliveState {
    status: ManagerLaneKeepAliveStatus,
    /// Bumped by each `record_user_check`, so a check that was in flight when the user's verb answered
    /// does not overwrite the newer outcome.
    generation: u64,
    started: bool,
    stopped: bool,
    /// The running loop's cancel signal.
    pub(super) cancel: Option<Arc<KeepAliveCancel>>,
    /// How many loops `start` and `record_user_check` have launched: lets a test prove a launch did
    /// not happen without waiting on a thread.
    pub(super) loop_launches: usize,
}

impl ManagerLaneKeepAlive {
    pub fn new(check: Check, sleeper: Box<dyn KeepAliveSleeper>, clock: Clock, spawner: Spawner) -> Arc<Self> {
        Arc::new_cyclic(|this| ManagerLaneKeepAlive {
            check,
            sleeper,
            clock,
            spawner,
            state: Mutex::new(KeepAliveState {
                status: ManagerLaneKeepAliveStatus { outcome: None, checked_at: None, automatic: true },
                generation: 0,
                started: false,
                stopped: false,
                cancel: None,
                loop_launches: 0,
            }),
            this: this.clone(),
        })
    }

    /// The cached status: what `GET /api/lane` serves.
    pub fn latest(&self) -> ManagerLaneKeepAliveStatus {
        self.lock().status.clone()
    }

    /// One check. Its outcome becomes the cached status unless a `record_user_check` came in while the
    /// check was in flight; the policy's step is returned either way.
    pub fn tick(&self) -> ManagerLaneKeepAliveStep {
        let snapshot = self.lock().generation;
        let check = (self.check)();
        let step = ManagerLaneKeepAlivePolicy::next_after_check(&check);
        let mut state = self.lock();
        if state.generation == snapshot {
            state.status = ManagerLaneKeepAliveStatus {
                outcome: Some(check.outcome),
                checked_at: Some((self.clock)()),
                automatic: step != ManagerLaneKeepAliveStep::Stop,
            };
        }
        step
    }

    /// Start the loop; the first check runs at once. Calling it again does nothing.
    pub fn start(&self) {
        let mut state = self.lock();
        if state.started {
            return;
        }
        state.started = true;
        self.launch(state, None);
    }

    /// Stop the loop: it is cancelled and its wait woken, never joined. A later `record_user_check`
    /// updates the status but starts no loop.
    pub fn stop(&self) {
        let mut state = self.lock();
        state.stopped = true;
        if let Some(cancel) = state.cancel.take() {
            cancel.cancel();
        }
    }

    /// The check of the user's own lane verb. Its outcome becomes the cached status, and a
    /// started loop restarts from it by the policy that judges the automatic check: after a
    /// wait when the policy says wait, not at all when it says stop.
    pub fn record_user_check(&self, check: ManagerLaneCheck) {
        let step = ManagerLaneKeepAlivePolicy::next_after_check(&check);
        let mut state = self.lock();
        state.generation += 1;
        state.status = ManagerLaneKeepAliveStatus {
            outcome: Some(check.outcome),
            checked_at: Some((self.clock)()),
            automatic: step != ManagerLaneKeepAliveStep::Stop,
        };
        if !state.started || state.stopped {
            return;
        }
        if let Some(cancel) = state.cancel.take() {
            cancel.cancel();
        }
        if let ManagerLaneKeepAliveStep::Wait { seconds } = step {
            self.launch(state, Some(seconds));
        }
    }

    /// How many loops have been launched.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))] // read by tests only
    pub fn loop_launches(&self) -> usize {
        self.lock().loop_launches
    }

    /// The state, recovered if a holder panicked: every update replaces whole fields.
    fn lock(&self) -> MutexGuard<'_, KeepAliveState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
