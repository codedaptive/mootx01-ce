use super::helpers::sensitivity_raw;
use super::InventorySnapshotDrawer;

impl InventorySnapshotDrawer {
    /// Current inventory eligibility follows the estate's non-tombstoned
    /// drawer predicate.
    pub fn is_eligible(&self) -> bool {
        self.tombstoned_at.is_none()
    }

    /// Bulk visibility follows the adjective sensitivity field (bits 6–11).
    /// Decode rejects reserved values, so this never falls back to Normal.
    pub fn is_bulk_visible(&self) -> bool {
        matches!(sensitivity_raw(self.adjective_bitmap), 0 | 16)
    }
}
