//! The listing order of a snapshot's rows, refusing a duplicate memory id.

use std::collections::HashSet;

use super::{MemoryListError, MemoryListSnapshotRow};

/// Sort into the listing order (`ORDER_RULE`). The order is total only because
/// a duplicate memory_id is refused below: two rows can never compare equal.
pub(super) fn ordered_rows(
    mut rows: Vec<MemoryListSnapshotRow>,
) -> Result<Vec<MemoryListSnapshotRow>, MemoryListError> {
    rows.sort_by(|left, right| {
        right
            .event_time
            .cmp(&left.event_time)
            .then_with(|| left.memory_id.as_bytes().cmp(right.memory_id.as_bytes()))
    });
    let mut seen = HashSet::with_capacity(rows.len());
    if rows.iter().any(|row| !seen.insert(row.memory_id)) {
        return Err(MemoryListError::operational(
            "inventory_unavailable",
            "The complete authorized memory inventory is unavailable.",
            true,
        ));
    }
    Ok(rows)
}
