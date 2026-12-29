//! SnapshotRecord: a row of the `snapshot_registry` table.

use super::SnapshotId;
use substrate_types::hlc::HLC;

/// A row in the `snapshot_registry` table.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotRecord {
    pub snapshot_id: SnapshotId,
    pub hlc: HLC,
    pub label: Option<String>,
    /// Wall-clock creation time as seconds since Unix epoch.
    pub created_at: i64,
}
