//! `CommunityTransferCoordinator::export_destination`:
//! `moot_community_transfer_export_destination`.
//!
//! No test file of its own: tests/integration/community_transfer/export_plan.rs
//! (`selection_ignores_display_name_and_file_name`) and
//! tests/integration/community_transfer/destination_exists.rs check it.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::export_destination_outcome::ExportDestinationOutcome;
use super::export_entry_exists::export_entry_exists;
use super::transfer_constants::{DESTINATION_EXISTS, PERMISSION_REVOKED};
use super::validate_file_name::validate_file_name;
use crate::community::resolve_bookmark;

impl CommunityTransferCoordinator {
    /// denied{permission-revoked} unless the bookmark names an existing
    /// directory; denied{destination-exists} when `file_name` is a valid name
    /// and an entry is already at it; else selected. Writes nothing; a name
    /// that fails validation is still selected (export_plan refuses it, S-530).
    pub fn export_destination(&self, bookmark: &[u8], file_name: &str) -> Value {
        match resolve_bookmark(bookmark).filter(|dir| dir.is_dir()) {
            None => ExportDestinationOutcome::Denied { reason: PERMISSION_REVOKED.to_owned() },
            Some(dir) if validate_file_name(file_name, &dir).is_none() && export_entry_exists(&dir.join(file_name)) => {
                ExportDestinationOutcome::Denied { reason: DESTINATION_EXISTS.to_owned() }
            }
            Some(_) => ExportDestinationOutcome::Selected,
        }
        .to_json()
    }
}
