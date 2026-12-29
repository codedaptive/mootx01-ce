//! `VaultWatchState`: the state a `VaultWatcher` shares with its poll loop.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use super::change_handler::ChangeHandler;
use super::next_poll_wait::next_poll_wait;
use super::poll_wait::PollWait;
use super::resident_vault_files::ResidentVaultFiles;
use super::shared_watch_state::SharedWatchState;
use super::snapshot_delta::SnapshotDelta;

/// A watcher's running flag, generation, handler and last snapshot.
pub(super) struct VaultWatchState {
    pub(super) running: bool,
    /// Bumped by every `stop`; a loop started in an earlier generation exits.
    pub(super) generation: u64,
    /// The handler passed to `start`, so the loop and `check_now` deliver
    /// through the same path; `None` while stopped.
    pub(super) handler: Option<ChangeHandler>,
    /// Last-seen modification times, keyed by vault-relative path.
    pub(super) last_seen: HashMap<String, Option<SystemTime>>,
}

impl VaultWatchState {
    /// Stopped, generation 0, no handler and an empty snapshot.
    pub(super) fn shared() -> SharedWatchState {
        let state = Self { running: false, generation: 0, handler: None, last_seen: HashMap::new() };
        Arc::new((Mutex::new(state), Condvar::new()))
    }

    /// The state, also after a thread panicked while holding it.
    pub(super) fn lock(shared: &SharedWatchState) -> MutexGuard<'_, Self> {
        shared.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Read the current files, keep them as the snapshot and return the delta
    /// from the previous one.
    pub(super) fn advance(&mut self, files: &dyn ResidentVaultFiles) -> SnapshotDelta {
        let current = files.markdown_modification_times();
        let delta = SnapshotDelta::between(&self.last_seen, &current);
        self.last_seen = current;
        delta
    }

    /// Poll and pass a non-empty delta to the handler, called outside the
    /// lock so it may call back into the watcher. No-op with no handler.
    pub(super) fn deliver(files: &dyn ResidentVaultFiles, shared: &SharedWatchState) {
        let (handler, delta) = {
            let mut state = Self::lock(shared);
            let Some(handler) = state.handler.clone() else { return };
            (handler, state.advance(files))
        };
        if !delta.changed.is_empty() || !delta.deleted.is_empty() {
            handler(delta.changed, delta.deleted);
        }
    }

    /// Wait one interval: true when it elapsed, false as soon as the watcher
    /// is stopped or no longer in `generation`.
    pub(super) fn wait_for_tick(shared: &SharedWatchState, interval: Duration, generation: u64) -> bool {
        let start = Instant::now();
        // An interval too long to add to now has no deadline: it waits in
        // steps of itself and never elapses.
        let bounded = start.checked_add(interval).is_some();
        let mut state = Self::lock(shared);
        loop {
            let still_current = state.running && state.generation == generation;
            match next_poll_wait(interval, bounded.then(|| start.elapsed()), still_current) {
                PollWait::Stop => return false,
                PollWait::Elapsed => return true,
                PollWait::Wait(remaining) => {
                    state = shared.1.wait_timeout(state, remaining).unwrap_or_else(PoisonError::into_inner).0;
                }
            }
        }
    }
}
