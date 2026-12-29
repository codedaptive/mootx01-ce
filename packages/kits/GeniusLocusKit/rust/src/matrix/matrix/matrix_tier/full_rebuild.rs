// matrix/matrix/matrix_tier/full_rebuild.rs — both rebuild passes (F/O/C, then
// T) merged into one tier.
use std::collections::HashMap;
use substrate_types::hlc::HLC;

use crate::audit::{EntryUUID, UnifiedAuditLog};
use crate::matrix::MatrixTier;

impl MatrixTier {
    /// Rebuild all matrix components (F, O, C, T) from the unified audit log
    /// in a single call.
    ///
    /// Runs both passes and
    /// merges the temporal tier's T matrix and watermark into the F/O/C tier:
    ///
    ///   Pass 1 (`rebuild`):          populates F, O, C, live_row_count, last_hlc.
    ///   Pass 2 (`rebuild_temporal`): populates T, temporal_watermark_hlc.
    ///
    /// The merge is direct because `temporal_causality` and
    /// `temporal_watermark_hlc` are public. Both fields
    /// are overwritten from the temporal tier because a fresh `MatrixTier::new()`
    /// starts both at their zero values.
    ///
    /// Use this for hydrate-on-launch sequences
    /// where the ordering contract is:
    ///   1. rows copied
    ///   2. audit events copied
    ///   3. matrix rebuild (both passes, in order)
    pub fn full_rebuild(log: &UnifiedAuditLog, event_times: &HashMap<EntryUUID, i64>) -> Self {
        // Pass 1: F, O, C, live_row_count, last_hlc.
        let mut tier = MatrixTier::rebuild(log);
        // Pass 2: T, temporal_watermark_hlc. Keys off event_time; the
        // map is empty for streaming/conformance (event_time == capture_time).
        let t_tier = MatrixTier::rebuild_temporal_from(log, HLC::ZERO, event_times);
        // Merge T into the F/O/C tier. Fields are pub, so no helper is needed.
        tier.temporal_causality = t_tier.temporal_causality;
        tier.temporal_watermark_hlc = t_tier.temporal_watermark_hlc;
        tier
    }
}
