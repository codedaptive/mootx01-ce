//! `VaultWatcher`: a polling watcher over a vault's `.md` files.
//!
//! A polling loop rather than a platform file-event API keeps the watcher the
//! same on every platform. The poll interval governs the maximum detection
//! latency.
//!
//! "Debounce" is achieved by collecting all changed paths within each poll
//! interval and delivering them in a single batch. Multiple rapid file events
//! (e.g. Obsidian saving frontmatter then body) collapse into one reconcile
//! call.
//!
//! The watcher tracks the modification time of every `.md` file in the vault
//! tree, listed by its `ResidentVaultFiles`, and delivers when any time
//! changes or a file appears or disappears. Hidden files and non-`.md` files
//! are ignored.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::disk_resident_vault_files::DiskResidentVaultFiles;
use super::resident_vault_files::ResidentVaultFiles;
use super::shared_watch_state::SharedWatchState;
use super::snapshot_delta::SnapshotDelta;
use super::vault_poll_interval::VAULT_POLL_INTERVAL;
use super::vault_resident_error::VaultResidentError;
use super::vault_watch_state::VaultWatchState;

/// A polling vault-directory watcher.
///
/// Call `start` to begin watching. The handler receives the vault-relative
/// paths (e.g. `"Projects/Sprint.md"`) of every file whose modification time
/// changed since the last poll, sorted, as its first argument. Vault deletions
/// (paths seen on an earlier poll and absent now) arrive, sorted, as its
/// second argument; the service decides what to do with them (report, do not
/// erase). A poll with neither is never delivered.
///
/// Polls run on one thread per `start`, which waits out each interval; `stop`
/// and dropping the watcher end it.
pub struct VaultWatcher {
    files: Arc<dyn ResidentVaultFiles>,
    /// Read by `VaultResidentService::start`, which refuses 0 before starting.
    pub(super) poll_interval_seconds: u64,
    shared: SharedWatchState,
}

impl VaultWatcher {
    /// A watcher over the vault on disk at `vault_path`, polling every
    /// `poll_interval_seconds`.
    pub fn new(vault_path: PathBuf, poll_interval_seconds: u64) -> Self {
        Self::with_files(Arc::new(DiskResidentVaultFiles { vault_path }), poll_interval_seconds)
    }

    /// A watcher whose polls read the modification times from `files`.
    pub(crate) fn with_files(files: Arc<dyn ResidentVaultFiles>, poll_interval_seconds: u64) -> Self {
        Self { files, poll_interval_seconds, shared: VaultWatchState::shared() }
    }

    /// Start polling; `on_change` is called on each poll that detects changes.
    /// The current files are the starting snapshot and are not delivered. A
    /// watcher already started keeps its handler and snapshot.
    ///
    /// A poll interval of 0 seconds is refused with
    /// `VaultResidentError::InvalidPollInterval` ("vault poll interval")
    /// before any file is read or thread started.
    pub fn start(
        &self,
        on_change: impl Fn(Vec<String>, Vec<String>) + Send + Sync + 'static,
    ) -> Result<(), VaultResidentError> {
        VaultResidentError::require_poll_interval(VAULT_POLL_INTERVAL, self.poll_interval_seconds)?;
        self.start_with_tick(on_change, None, None);
        Ok(())
    }

    /// Start with an optional cycle-entry tick that each interval calls instead
    /// of polling directly. The resident's tick acquires its gate before calling
    /// `poll`, so no delta is consumed while another resident import or export
    /// is in progress. A `baseline` is the starting snapshot in place of the
    /// current files, so changes made since it was taken are the first delta.
    pub(crate) fn start_with_tick(
        &self,
        on_change: impl Fn(Vec<String>, Vec<String>) + Send + Sync + 'static,
        on_tick: Option<Box<dyn Fn() + Send>>,
        baseline: Option<HashMap<String, Option<SystemTime>>>,
    ) {
        let generation = {
            let mut state = VaultWatchState::lock(&self.shared);
            if state.running {
                return;
            }
            state.running = true;
            state.handler = Some(Arc::new(on_change));
            state.last_seen = baseline.unwrap_or_else(|| self.files.markdown_modification_times());
            state.generation
        };
        let files = Arc::clone(&self.files);
        let shared = Arc::clone(&self.shared);
        let interval = Duration::from_secs(self.poll_interval_seconds);
        std::thread::spawn(move || {
            while VaultWatchState::wait_for_tick(&shared, interval, generation) {
                match &on_tick {
                    Some(tick) => tick(),
                    None => VaultWatchState::deliver(files.as_ref(), &shared),
                }
            }
        });
    }

    /// Stop polling. A delivery already in progress runs to completion; no
    /// poll starts after `stop` returns.
    pub fn stop(&self) {
        let mut state = VaultWatchState::lock(&self.shared);
        state.running = false;
        state.handler = None;
        state.generation = state.generation.wrapping_add(1);
        self.shared.1.notify_all();
    }

    /// Compare the current files with the last snapshot, keep the current
    /// files as the snapshot and return the delta, delivering nothing. `None`
    /// while the watcher is stopped.
    pub(crate) fn poll(&self) -> Option<SnapshotDelta> {
        let mut state = VaultWatchState::lock(&self.shared);
        state.running.then(|| state.advance(self.files.as_ref()))
    }

    /// Run one poll now and deliver any delta to the `start` handler.
    ///
    /// The default loop delivers the same way on each interval. Returns after
    /// the handler, so callers can observe its effects without waiting for the
    /// loop. No-op while the watcher is stopped.
    // Only `test_seams::check_watcher_now` calls it, for the integration tests;
    // the resident tick polls through `poll`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) fn check_now(&self) {
        VaultWatchState::deliver(self.files.as_ref(), &self.shared);
    }
}

impl Drop for VaultWatcher {
    /// A dropped watcher stops, so its poll thread does not outlive it.
    fn drop(&mut self) {
        self.stop();
    }
}
