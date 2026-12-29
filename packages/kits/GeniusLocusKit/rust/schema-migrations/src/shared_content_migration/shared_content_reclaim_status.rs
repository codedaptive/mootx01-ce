// Migration and reclaim status for the estate status and admin surface.

use super::SharedContentMigrationState;

/// Migration/reclaim status for the estate status/admin surface
/// (`shared_content_reclaim_status`).
#[derive(Debug, Clone, PartialEq)]
pub struct SharedContentReclaimStatus {
    /// The persisted migration state; None when no record exists.
    pub state: Option<SharedContentMigrationState>,
    /// The estimate captured at `reclaimPending`.
    pub estimated_reclaimable_bytes: Option<i64>,
    /// Filesystem bytes the completed maintenance pass actually released.
    pub reclaimed_bytes: Option<i64>,
    /// LIVE estimate from the storage maintenance surface (freelist + WAL
    /// bytes right now); None when the backend reports no estimate.
    pub live_reclaimable_bytes: Option<i64>,
}
