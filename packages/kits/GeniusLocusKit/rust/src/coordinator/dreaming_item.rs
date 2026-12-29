//! `DreamingItem`: The dreaming-queue job payload.

/// The dreaming-queue job payload.
///
/// Encoded as JSON in `Job.payload`. Field names are snake_case so payloads
/// are cross-port legible: the drainer can deserialise either port's output
/// without a schema adapter.
///
/// `recall_event_id` — 32-hex UUID (no hyphens), one per recall event, used
/// by the drainer to group co-recalled drawers in a single dreaming session.
/// `drawer_ids` — surfaced drawer ids in result order. Always ≥ 2 entries
/// (guard is applied by `enqueue_dreaming_item` before this struct is built).
/// `pub` rather than `pub(crate)` so a downstream drainer crate and
/// integration tests can decode the payload and verify the schema.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct DreamingItem {
    /// A fresh id generated per recall event (32-hex UUID, no hyphens).
    /// Matches the JobId shape convention.
    pub recall_event_id: String,
    /// Surfaced drawer ids in result order. Always ≥ 2 entries per spec §12.2.
    pub drawer_ids: Vec<String>,
}
