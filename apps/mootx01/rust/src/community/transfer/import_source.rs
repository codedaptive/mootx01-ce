//! `CommunityTransferCoordinator::import_source`:
//! `moot_community_transfer_import_source`.
//!
//! No test file of its own: the Swift twin `import_source_recognized` and
//! tests/integration/community_transfer/export_plan.rs
//! (`selection_ignores_display_name_and_file_name`,
//! `source_and_plan_resolve_failures_are_distinct`) check it.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::detect_format::detect_format;
use super::source_selection_outcome::SourceSelectionOutcome;
use super::transfer_constants::PERMISSION_REVOKED;
use crate::community::resolve_bookmark;

impl CommunityTransferCoordinator {
    /// selected{format} for the file the bookmark names, or
    /// denied{permission-revoked} when it names none. Reads only the file;
    /// `display_name` is not used.
    pub fn import_source(&self, bookmark: &[u8], _display_name: &str) -> Value {
        match resolve_bookmark(bookmark) {
            Some(path) => SourceSelectionOutcome::Selected { format: detect_format(&path) },
            None => SourceSelectionOutcome::Denied { reason: PERMISSION_REVOKED.to_owned() },
        }
        .to_json()
    }
}
