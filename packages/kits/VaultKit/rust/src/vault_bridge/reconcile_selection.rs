//! `VaultBridge::reconcile_selection`: the dry-run set a reconcile apply would import.

use super::missing_paths::missing_paths;
use super::VaultBridge;
use crate::error::VaultKitError;
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::handle::EstateHandle;
use std::collections::HashSet;

impl VaultBridge {
    pub fn reconcile_selection(
        &self,
        all_paths: &std::collections::HashSet<String>,
        candidate_paths: &std::collections::HashSet<String>,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<HashSet<String>, VaultKitError> {
        let drawer_state = self.existing_drawer_state(&lock_coordinator(&self.coordinator), handle, now)?;
        let missing = missing_paths(all_paths, candidate_paths, &drawer_state);
        Ok(candidate_paths.union(&missing).cloned().collect())
    }
}
