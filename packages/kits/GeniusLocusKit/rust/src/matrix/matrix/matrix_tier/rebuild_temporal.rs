// matrix/matrix/matrix_tier/rebuild_temporal.rs — the T rebuild entry points:
// from zero and from a given watermark.
use std::collections::HashMap;
use substrate_types::hlc::HLC;

use crate::audit::{EntryUUID, UnifiedAuditLog};
use crate::matrix::MatrixTier;

impl MatrixTier {
    /// Rebuild the T (temporal causality) matrix from the unified audit log.
    ///
    /// This is
    /// SEPARATE from `rebuild`, which populates F, C, and O. Temporal causality
    /// crosses *pairs* of rows captured at different times; F/O derive from
    /// individual rows. A full estate hydrate calls both:
    ///
    ///   let mut tier = MatrixTier::rebuild(&log);
    ///   let t_tier   = MatrixTier::rebuild_temporal(&log);
    ///   tier.temporal_causality    = t_tier.temporal_causality;
    ///   tier.temporal_watermark_hlc = t_tier.temporal_watermark_hlc;
    ///
    /// Implementation:
    ///   1. Filter log to capture/expunge verbs (same filter as `rebuild`).
    ///   2. Convert each UnifiedAuditEntry → TemporalAuditEntry using the
    ///      canonical after-value encoding:
    ///        .Bitmap(v)   → "bitmap:{v}"
    ///        .StringValue → "string:{s}"
    ///        .Integer(v)  → "integer:{v}"
    ///        .Bytes(b)    → "bytes:{count}"
    ///        .Null        → empty coord list (no coordinate, watermark advances)
    ///   3. Call `temporal_causality_fold::fold_with_decay` with ZERO start watermark
    ///      (full rebuild always replays the full log).
    ///   4. Map each TemporalCausalityKey → (source, target, lag_bucket) and
    ///      call `apply_temporal_event` for each delta.
    ///   5. Set `temporal_watermark_hlc` to the fold's returned new_watermark.
    ///
    /// The rebuild is idempotent on the same log: replaying the same log twice
    /// from a fresh MatrixTier produces a cell-equal result because T counts
    /// pairs and the fold is deterministic.
    pub fn rebuild_temporal(log: &UnifiedAuditLog) -> Self {
        Self::rebuild_temporal_from(log, HLC::ZERO, &HashMap::new())
    }

    /// Rebuild T starting from a given watermark. A full rebuild passes
    /// `HLC::ZERO` (process every entry as new); incremental hydration passes the
    /// persisted `temporal_watermark_hlc` so the fold emits only the new
    /// cross-pairs — including window-boundary pairs against pre-watermark
    /// entries — which merge additively onto the loaded T.
    pub fn rebuild_temporal_from(
        log: &UnifiedAuditLog,
        start_watermark: HLC,
        event_times: &HashMap<EntryUUID, i64>,
    ) -> Self {
        Self::rebuild_temporal_from_with_decay(log, start_watermark, event_times, None)
    }
}
