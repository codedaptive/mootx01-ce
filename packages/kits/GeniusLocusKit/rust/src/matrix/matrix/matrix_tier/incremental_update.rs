// matrix/matrix/matrix_tier/incremental_update.rs — the forward fold of a
// loaded snapshot over the entries past its cursors.
use std::collections::HashMap;
use substrate_types::hlc::HLC;

use super::add_signed::add_signed;
use crate::audit::{EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditVerb};
use crate::matrix::MatrixTier;

impl MatrixTier {
    /// Fold this (already-loaded snapshot) tier FORWARD over `log`, applying only
    /// the entries past the persisted cursors — the load-and-incremental-fold path
    /// that replaces a full rebuild on hydration so the matrix tier is read from
    /// its on-disk snapshot, never recomputed from the whole audit log on launch.
    ///
    /// F/O/C: replays capture/expunge/withdraw entries with `hlc > last_hlc`
    /// directly onto this tier via the shared `apply_capture_entries` (a row's
    /// fields share one HLC, so the cursor splits cleanly on row boundaries, and a
    /// post-snapshot expunge of a pre-snapshot row lands its `-1` on the existing
    /// count). T: re-folds the full log from `temporal_watermark_hlc`, so only the
    /// new cross-pairs — including window-boundary pairs against pre-watermark
    /// entries — are emitted and merged additively.
    ///
    /// Invariant (conformance-tested): for any whole-HLC split point, a snapshot
    /// `full_rebuild(prefix)` then `incremental_update(full_log)` equals
    /// `full_rebuild(full_log)` cell-for-cell.
    pub fn incremental_update(
        &mut self,
        log: &UnifiedAuditLog,
        event_times: &HashMap<EntryUUID, i64>,
    ) {
        // F/O/C — replay rows past the field cursor directly onto self.
        let fo_cursor = self.last_hlc;
        let new_entries: Vec<UnifiedAuditEntry> = log
            .ordered_entries()
            .into_iter()
            .filter(|e| e.hlc > fo_cursor)
            .collect();
        Self::apply_capture_entries(self, new_entries);

        // T — fold from the persisted temporal watermark (event_time space,
        // authored event time), but first check for backdated event_time entries among the
        // new-since-snapshot rows. A "new" row (capture HLC > fo_cursor) can
        // carry an event_time before the persisted temporal_watermark_hlc — a
        // common pattern in bulk historical imports. The incremental fold
        // identifies "new" entries by their substituted clock > watermark, so a
        // backdated row would be wrongly skipped and no T delta emitted, diverging
        // from the full rebuild.
        //
        // Conservative fallback: if any new capture/expunge entry has a substituted
        // temporal clock <= temporal_watermark_hlc, fall back to a full temporal
        // rebuild (start_watermark = ZERO) and REPLACE temporal_causality with
        // the result. Otherwise (the streaming case, monotonic event_time) keep
        // the fast incremental fold and merge additively.
        let t_watermark = self.temporal_watermark_hlc;
        let has_backdated = log
            .ordered_entries()
            .into_iter()
            .filter(|e| e.hlc > fo_cursor)
            .filter(|e| {
                matches!(e.verb, UnifiedAuditVerb::Capture | UnifiedAuditVerb::Expunge)
            })
            .any(|e| {
                let sub_clock = match event_times.get(&e.row_id) {
                    Some(&ev) => HLC {
                        physical_time: ev,
                        logical_count: e.hlc.logical_count,
                        node_id: e.hlc.node_id,
                    },
                    None => e.hlc,
                };
                sub_clock <= t_watermark
            });
        let t_start = if has_backdated { HLC::ZERO } else { t_watermark };
        let t_delta = MatrixTier::rebuild_temporal_from(log, t_start, event_times);
        if has_backdated {
            // Full T rebuild: replace all existing T cells rather than merging,
            // because the rebuild result already encodes every cross-pair from
            // the complete log (including pairs the snapshot had accumulated).
            self.temporal_causality = t_delta.temporal_causality;
        } else {
            // Incremental fold: merge only the new cross-pairs additively.
            for (key, count) in t_delta.temporal_causality {
                add_signed(&mut self.temporal_causality, key, count);
            }
        }
        if t_delta.temporal_watermark_hlc > self.temporal_watermark_hlc {
            self.temporal_watermark_hlc = t_delta.temporal_watermark_hlc;
        }
    }
}
