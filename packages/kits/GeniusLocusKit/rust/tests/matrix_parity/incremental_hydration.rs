// codechi:test rit
//! Incremental hydration conformance: a persisted snapshot loaded forward
//! equals a full rebuild at every whole-HLC split.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb,
};
use genius_locus_kit::matrix::MatrixTier;

use super::support::hlc;

// MARK: - Incremental hydration conformance (persist + load-forward)

// Helpers for the incremental conformance test — mirror the Swift
// `incrementalUpdateMatchesFullRebuildAtEverySplit` cap/exp/wdr helpers.
fn cap_e(row: EntryUUID, field: &str, bm: u64, h: HLC) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus, h, UnifiedAuditVerb::Capture, row, field.to_string(),
        UnifiedAuditValue::Null, UnifiedAuditValue::Bitmap(bm), None,
    )
}
fn exp_e(row: EntryUUID, field: &str, bm: u64, h: HLC) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus, h, UnifiedAuditVerb::Expunge, row, field.to_string(),
        UnifiedAuditValue::Bitmap(bm), UnifiedAuditValue::Bitmap(bm), None,
    )
}
fn wdr_e(row: EntryUUID, h: HLC) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus, h, UnifiedAuditVerb::Withdraw, row, "bm.a".to_string(),
        UnifiedAuditValue::Null, UnifiedAuditValue::Null, None,
    )
}

/// For EVERY whole-HLC split point, a snapshot `full_rebuild(prefix)` then
/// `incremental_update(full_log)` must equal `full_rebuild(full_log)` cell-for-
/// cell — F, O, T, live_row_count, and both HLC cursors. Mirrors Swift
/// `incrementalUpdateMatchesFullRebuildAtEverySplit`. Exercises a cross-cursor
/// expunge and a withdraw — the cases a naive delta-rebuild-then-merge corrupts.
///
/// Splits are whole-HLC only: a row's multi-field capture is one atomic
/// transaction sharing one HLC, and a snapshot is taken over committed state, so
/// the cursor never lands mid-row.
#[test]
fn incremental_update_matches_full_rebuild_at_every_split() {
    let row_a = EntryUUID([1u8; 16]);
    let row_b = EntryUUID([2u8; 16]);
    let row_c = EntryUUID([3u8; 16]);
    let row_d = EntryUUID([4u8; 16]);

    let entries: Vec<UnifiedAuditEntry> = vec![
        cap_e(row_a, "bm.a", 0b101, hlc(1_000)),
        cap_e(row_b, "bm.a", 0b001, hlc(2_000)),
        cap_e(row_b, "bm.b", 0b010, hlc(2_000)),
        cap_e(row_c, "bm.a", 0b111, hlc(3_000)),
        exp_e(row_a, "bm.a", 0b101, hlc(4_000)), // cross-cursor expunge of row_a
        wdr_e(row_b, hlc(5_000)),                // withdraw row_b
        cap_e(row_d, "bm.a", 0b011, hlc(6_000)),
        cap_e(row_d, "bm.b", 0b100, hlc(6_000)),
    ];

    let mut full_log = UnifiedAuditLog::new();
    for e in &entries {
        full_log.add(e.clone());
    }
    let full = MatrixTier::full_rebuild(&full_log, &std::collections::HashMap::new());

    let n = entries.len();
    for k in 1..=n {
        // Whole-HLC boundary only: skip a split that would cut a same-HLC row.
        if k != n && entries[k - 1].hlc == entries[k].hlc {
            continue;
        }
        let mut prefix_log = UnifiedAuditLog::new();
        for e in entries.iter().take(k) {
            prefix_log.add(e.clone());
        }
        let mut snapshot =
            MatrixTier::full_rebuild(&prefix_log, &std::collections::HashMap::new()); // persisted state
        snapshot.incremental_update(&full_log, &std::collections::HashMap::new()); // load-forward

        assert_eq!(snapshot.field_presence, full.field_presence, "F differs at split {k}");
        assert_eq!(snapshot.co_occurrence, full.co_occurrence, "O differs at split {k}");
        assert_eq!(snapshot.temporal_causality, full.temporal_causality, "T differs at split {k}");
        assert_eq!(snapshot.live_row_count, full.live_row_count, "live_row_count differs at split {k}");
        assert_eq!(snapshot.last_hlc, full.last_hlc, "last_hlc differs at split {k}");
        assert_eq!(
            snapshot.temporal_watermark_hlc, full.temporal_watermark_hlc,
            "temporal_watermark differs at split {k}"
        );
    }
}
