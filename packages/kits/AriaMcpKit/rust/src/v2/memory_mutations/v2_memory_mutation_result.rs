//! `V2MemoryMutationResult`: the typed result of one memory mutation.

use uuid::Uuid;

use super::{V2MemoryMutationOperation, V2MemoryMutationOutcome, V2MutationResponsePayload, V2TunnelReviewReceipt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MemoryMutationResult {
    pub operation: V2MemoryMutationOperation,
    pub outcome: V2MemoryMutationOutcome,
    pub memory_id: Option<Uuid>,
    pub tunnel_id: Option<Uuid>,
    pub tunnel_review: Option<V2TunnelReviewReceipt>,
    /// IDs of lineage siblings within the caller's unlock that were refused
    /// (S-3, an id that is not a UUID, or the gate), not tombstoned.
    /// Lowercased at the CoordinatorMemoryMutationLower boundary so callers do
    /// not need to normalize. Non-erase operations always carry an empty vec.
    pub refused_sibling_ids: Vec<String>,
    /// Erase only: records skipped because their tier, read up, is above the
    /// caller's unlock (LOCUSKIT_SPEC § B-8c). Never named; rendered as
    /// `meta.skippedAboveUnlock`. Zero for every other operation.
    pub skipped_above_unlock: usize,
    /// Erase only: records skipped as not public under the exportable-only
    /// posture. The Rust ARIA door has no exportable-only setting, so this is
    /// always zero here; rendered as `meta.skippedNotExportable` so the reply
    /// carries the full erase key set. Zero for every other operation.
    pub skipped_not_exportable: usize,
    /// Erase only: records tombstoned (the target and every scrubbed
    /// sibling); zero when the target was skipped. Rendered as
    /// `meta.tombstonedCount`. Zero for every other operation.
    pub tombstoned_count: usize,
    /// Per-operation response payload for the schema-declared output key set.
    /// Set by every non-review service method.  Review operations populate
    /// `tunnel_review` instead.
    pub payload: Option<V2MutationResponsePayload>,
}
