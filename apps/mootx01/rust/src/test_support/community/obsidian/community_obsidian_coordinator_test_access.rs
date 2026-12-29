//! `CommunityObsidianCoordinatorTestAccess`: the coordinator's state lock and
//! service steps for tests outside the crate. The methods are crate-private on
//! the coordinator; this trait has the same names, so a test body calls
//! `c.start_service(&mut runtime, vault)` with the trait in scope.

use std::path::Path;
use std::sync::MutexGuard;

use crate::community::obsidian::obsidian_runtime::ObsidianRuntime;
use crate::community::obsidian::CommunityObsidianCoordinator;

pub trait CommunityObsidianCoordinatorTestAccess {
    /// The state lock, taken as it is when poisoned.
    fn runtime(&self) -> MutexGuard<'_, ObsidianRuntime>;
    /// Stops any running sync, then starts it on `vault` and writes the
    /// checkpoint.
    fn start_service(&self, runtime: &mut ObsidianRuntime, vault: &Path) -> Result<(), String>;
    /// Stops the sync when it is running.
    fn stop_service(&self, runtime: &mut ObsidianRuntime);
    /// Sets the interrupted phase and persists the interruption.
    fn mark_interrupted(&self, runtime: &mut ObsidianRuntime, reason: &str, retryable: bool);
}

impl CommunityObsidianCoordinatorTestAccess for CommunityObsidianCoordinator {
    fn runtime(&self) -> MutexGuard<'_, ObsidianRuntime> {
        CommunityObsidianCoordinator::runtime(self)
    }

    fn start_service(&self, runtime: &mut ObsidianRuntime, vault: &Path) -> Result<(), String> {
        CommunityObsidianCoordinator::start_service(self, runtime, vault)
    }

    fn stop_service(&self, runtime: &mut ObsidianRuntime) {
        CommunityObsidianCoordinator::stop_service(self, runtime)
    }

    fn mark_interrupted(&self, runtime: &mut ObsidianRuntime, reason: &str, retryable: bool) {
        CommunityObsidianCoordinator::mark_interrupted(self, runtime, reason, retryable)
    }
}
