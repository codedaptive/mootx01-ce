//! flush: replicate from the in-memory working state into a durable backend.

use super::{replicate, ReplicationCursor, ReplicationError};
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;

/// Flush a source storage into a destination storage.
///
/// Convenience wrapper around `replicate(source, destination, schema)`.
/// Names the direction explicitly: the source is the in-memory working state;
/// the destination is the durable backend that receives the full snapshot.
pub fn flush(
    source: &dyn Storage,
    destination: &dyn Storage,
    schema: &SchemaDeclaration,
) -> Result<ReplicationCursor, ReplicationError> {
    replicate(source, destination, schema)
}
