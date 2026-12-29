//! hydrate: replicate from a durable source into a fresh storage.

use super::{replicate, ReplicationCursor, ReplicationError};
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;

/// Hydrate a fresh storage from a durable source.
///
/// Convenience wrapper around `replicate(durable, in_memory, schema)`.
/// Call on a freshly-opened InMemoryStorage instance.
pub fn hydrate(
    in_memory: &dyn Storage,
    durable: &dyn Storage,
    schema: &SchemaDeclaration,
) -> Result<ReplicationCursor, ReplicationError> {
    replicate(durable, in_memory, schema)
}
