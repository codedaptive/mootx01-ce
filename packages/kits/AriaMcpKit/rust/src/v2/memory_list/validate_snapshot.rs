//! The row-count and byte limits a captured snapshot must stay within.

use super::{MemoryListError, MemoryListSnapshot, SNAPSHOT_MAX_ROWS_PER_TABLE, SNAPSHOT_MAX_SERIALIZED_BYTES};

pub(super) fn validate_snapshot(snapshot: &MemoryListSnapshot) -> Result<(), MemoryListError> {
    if snapshot.drawer_rows > SNAPSHOT_MAX_ROWS_PER_TABLE
        || snapshot.node_rows > SNAPSHOT_MAX_ROWS_PER_TABLE
    {
        return Err(MemoryListError::inventory_too_large(
            "The inventory snapshot exceeds the 250000-row table limit.",
        ));
    }
    if snapshot.serialized_row_bytes > SNAPSHOT_MAX_SERIALIZED_BYTES {
        return Err(MemoryListError::inventory_too_large(
            "The inventory snapshot exceeds the 128 MiB storage-row limit.",
        ));
    }
    Ok(())
}
