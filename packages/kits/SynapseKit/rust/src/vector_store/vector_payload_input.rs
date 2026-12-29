//! `VectorPayloadInput`: one row of a bulk `add_payloads` call.

use super::*;

/// One row of input for the bulk `VectorStore::add_payloads` path.
///
/// Bundles a `VectorPayload` with the index metadata that a single
/// `add_payload` call would otherwise take as separate arguments. The
/// import/migration path builds a slice of these and submits them in one
/// batch so the resident array, sidecar, and indexes are updated once for
/// the whole batch rather than once per row.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorPayloadInput {
    /// The owning item (drawer/chunk) id. Joins to `vectors.item_id`.
    pub item_id: String,
    /// 0 for single-vector models; token position for late-interaction.
    pub vector_index: u32,
    /// The typed vector payload (binary, float32, or int8).
    pub payload: VectorPayload,
    /// The embedding model id.
    pub model_id: String,
    /// The embedding model version.
    pub model_version: String,
    /// Filing time in epoch milliseconds, supplied by the caller. The engine never
    /// reads the system clock (determinism discipline). The value is stored
    /// unchanged as `TypedValue::Timestamp`, which PersistenceKit writes as ISO8601 TEXT.
    pub filed_at_ms: i64,
}
