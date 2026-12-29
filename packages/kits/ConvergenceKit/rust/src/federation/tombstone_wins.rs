use super::*;

/// Decide whether an incoming tombstone should delete the local row.
///
/// The tombstone wins (returns `true`, caller should delete) iff its HLC is
/// >= ALL local per-column HLCs. If even one column has an HLC strictly greater
/// than the tombstone, the row was edited after the delete — the edit wins
/// and the row is preserved (edit-beats-delete).
///
/// WHY empty local map → tombstone wins:
/// An empty `local_column_hlcs` means this row has never been written under
/// fieldLevelLWW (e.g., created before the policy was enabled). There are no
/// column-grain edits to protect, so the tombstone wins unconditionally.
pub(super) fn tombstone_wins(tombstone_hlc: PackedHLC, local_column_hlcs: &ColumnHLCMap) -> bool {
    if local_column_hlcs.is_empty() {
        return true;
    }
    // Tombstone wins iff its HLC is >= every local column HLC.
    // A single column with a strictly higher HLC keeps the row alive.
    for (_, &local_hlc) in &local_column_hlcs.entries {
        if local_hlc > tombstone_hlc {
            return false; // edit-beats-delete: this column was written more recently
        }
    }
    true
}
