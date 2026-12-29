// derivation_sync_storage/source_access.rs — SourceAccess, the host's current-access check on a
// source drawer.

use convergence_kit::types::SyncResult;
use persistence_kit::StorageRow;

/// Checks current access to a source drawer, given the id the row names and its first stored copy; an error is not a denial.
pub type SourceAccess = dyn Fn(&str, &StorageRow) -> SyncResult<bool> + Send + Sync;
