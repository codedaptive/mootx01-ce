//! replicate: the full-snapshot copy of one storage into another.

use super::replicate_full::replicate_full;
use super::{ReplicationCursor, ReplicationError};
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;

// MARK: - replicate

/// Copy the full projected state of `source` into `destination`.
///
/// Always performs a full snapshot: every row in every schema-declared table,
/// all audit events, and all blobs are copied atomically in a serializable
/// transaction. The operation is idempotent — a second call with no source
/// changes runs the upsert (ON CONFLICT DO UPDATE) for each existing row but
/// does not create duplicate rows in the destination.
///
/// - `source`: Storage to read from (must be open).
/// - `destination`: Storage to write to (must be open).
/// - `schema`: Schema declaration governing which tables to copy.
///   Must be the same schema applied to both backends.
///
/// Returns a `ReplicationCursor` with HLC watermark and row/event counts.
/// For session-oriented incremental replication use `IncrementalReplicationSession`.
pub fn replicate(
    source: &dyn Storage,
    destination: &dyn Storage,
    schema: &SchemaDeclaration,
) -> Result<ReplicationCursor, ReplicationError> {
    replicate_full(source, destination, schema)
}
