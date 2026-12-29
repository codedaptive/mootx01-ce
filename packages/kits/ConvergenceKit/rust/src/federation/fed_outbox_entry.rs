use super::*;

// ---- _fed_outbox helpers ----

/// A single pending outbound record in the Federation durable outbox.
/// The payload blob is a JSON-encoded
/// `SyncRecord` — the complete wire unit delivered to the relay transport.
pub(super) struct FedOutboxEntry {
    pub(super) id: Uuid,
    pub(super) table_name: String,
    pub(super) row_key: String,
    /// Full-width `HLC.wire_bytes()`. Used for coalescing: the entry decoding
    /// to the lower HLC is discarded when two entries share the same
    /// (table_name, row_key). The wire bytes carry physical time, logical count
    /// and node id losslessly.
    pub(super) hlc_wire: Vec<u8>,
    /// JSON-encoded SyncRecord — pre-encoded at observe time.
    pub(super) payload: Vec<u8>,
    /// ISO8601 wall-clock TEXT (schema invariant: never REAL). Observability only.
    pub(super) enqueued_at: String,
}
