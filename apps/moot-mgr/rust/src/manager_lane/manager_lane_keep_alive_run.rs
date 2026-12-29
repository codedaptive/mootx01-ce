//! `ManagerLaneKeepAlive`'s loop: an optional first wait, then check and wait by the
//! policy until it says stop or the loop is cancelled (a cancelled wait ends it); and the
//! launch that hands a new loop to the spawner.

use std::sync::{Arc, MutexGuard};

use super::keep_alive_cancel::KeepAliveCancel;
use super::manager_lane_keep_alive::{KeepAliveState, ManagerLaneKeepAlive};
use super::manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;

impl ManagerLaneKeepAlive {
    /// Launch one loop with a fresh cancel signal, handing it to the spawner after the
    /// state's lock is released.
    pub(super) fn launch(&self, mut state: MutexGuard<'_, KeepAliveState>, first_wait: Option<u64>) {
        let Some(this) = self.this.upgrade() else {
            return;
        };
        let cancel = Arc::new(KeepAliveCancel::default());
        state.cancel = Some(Arc::clone(&cancel));
        state.loop_launches += 1;
        drop(state);
        (self.spawner)(Box::new(move || this.run_until_cancelled(first_wait, &cancel)));
    }

    /// Run one loop on the calling thread with a cancel signal nothing else holds.
    #[cfg_attr(not(feature = "test-support"), allow(dead_code))] // called by tests only
    pub fn run(&self, first_wait: Option<u64>) {
        self.run_until_cancelled(first_wait, &KeepAliveCancel::default());
    }

    /// The loop `start` and `record_user_check` launch, ended by `cancel`.
    fn run_until_cancelled(&self, first_wait: Option<u64>, cancel: &KeepAliveCancel) {
        if let Some(seconds) = first_wait {
            if !self.sleeper.sleep(seconds, cancel) {
                return;
            }
        }
        while !cancel.is_cancelled() {
            let ManagerLaneKeepAliveStep::Wait { seconds } = self.tick() else {
                return;
            };
            if cancel.is_cancelled() || !self.sleeper.sleep(seconds, cancel) {
                return;
            }
        }
    }
}
