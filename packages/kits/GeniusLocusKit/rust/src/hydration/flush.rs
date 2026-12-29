use super::{open_estate_layout, replication_schema};
use crate::estate_format::open_refusal_text;
use persistence_kit::{replication::{self, ReplicationCursor, ReplicationError}, storage::Storage};

/// Flush an in-memory storage into a durable storage.
pub fn flush(
    in_memory: &dyn Storage,
    durable: &dyn Storage,
) -> Result<ReplicationCursor, ReplicationError> {
    for storage in [in_memory, durable] {
        open_estate_layout(storage)
            .map_err(|e| ReplicationError::StorageFailure { detail: open_refusal_text(&e) })?;
    }
    replication::flush(in_memory, durable, &replication_schema())
}
