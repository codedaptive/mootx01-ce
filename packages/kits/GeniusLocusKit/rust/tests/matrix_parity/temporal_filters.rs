// codechi:test rit
//! What rebuild_temporal leaves out of T: non-capture/expunge verbs and
//! the wikidataQID coordinate.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb,
};
use genius_locus_kit::matrix::{MatrixTemporalKey, MatrixTier, MatrixValueCoord};

use super::support::capture;

/// Non-capture/expunge verbs (e.g. Recall, Mutate) are ignored by rebuild_temporal.
/// This mirrors the Swift filter: `.filter { $0.verb == .capture || $0.verb == .expunge }`.
#[test]
fn rebuild_temporal_ignores_non_capture_expunge_verbs() {
    let h0 = HLC::new(0, 0, 1);
    let h1 = HLC::new(60_000, 0, 1);

    let row_a = EntryUUID([0x11; 16]);
    let row_b = EntryUUID([0x22; 16]);

    let mut log = UnifiedAuditLog::new();
    // A Recall verb — should be ignored by rebuild_temporal.
    log.add(UnifiedAuditEntry::new(
        AuditTier::Locus,
        h0,
        UnifiedAuditVerb::Recall,
        row_a,
        "f.src".to_string(),
        UnifiedAuditValue::Null,
        UnifiedAuditValue::Bitmap(1),
        None,
    ));
    // A Capture verb — should be processed.
    log.add(capture(row_b, "f.tgt", UnifiedAuditValue::Bitmap(2), h1));

    let tier = MatrixTier::rebuild_temporal(&log);

    // The Recall entry is ignored — no source coord — so no T pairs.
    assert!(
        tier.temporal_causality.is_empty(),
        "non-capture/expunge verbs must not contribute to T"
    );
    // Watermark advances to last capture entry.
    assert_eq!(tier.temporal_watermark_hlc, h1);
}

/// The wikidataQID coordinate is excluded from T but retained in O. QID is the
/// high-cardinality per-content concept: valuable for within-event co-occurrence
/// (O) but noise + the dominant key-explosion term as a cross-event temporal (T)
/// coordinate. Mirrors Swift MatrixTierTests.wikidataQidExcludedFromTemporal.
#[test]
fn wikidata_qid_excluded_from_temporal_but_kept_in_cooccurrence() {
    let h0 = HLC::new(0, 0, 1);
    let h1 = HLC::new(300_000, 0, 1); // 5 minutes apart → within window
    let row_a = EntryUUID([0x31; 16]);
    let row_b = EntryUUID([0x32; 16]);

    let mut log = UnifiedAuditLog::new();
    // Each event carries a bitmap field AND a wikidataQID concept coordinate.
    log.add(capture(row_a, "bm.x", UnifiedAuditValue::Bitmap(1), h0));
    log.add(capture(row_a, "wikidataQID", UnifiedAuditValue::Integer(111), h0));
    log.add(capture(row_b, "bm.x", UnifiedAuditValue::Bitmap(2), h1));
    log.add(capture(row_b, "wikidataQID", UnifiedAuditValue::Integer(222), h1));

    // T: no temporal key may touch the wikidataQID field, and the bitmap
    // cross-pair must still be present (T is not empty).
    let t = MatrixTier::rebuild_temporal(&log);
    assert!(
        t.temporal_causality.keys().all(|k| {
            k.source.field_path != "wikidataQID" && k.target.field_path != "wikidataQID"
        }),
        "no T key may involve the wikidataQID coordinate"
    );
    let bm_src = MatrixValueCoord::new("bm.x", UnifiedAuditValue::Bitmap(1));
    let bm_tgt = MatrixValueCoord::new("bm.x", UnifiedAuditValue::Bitmap(2));
    let bm_key = MatrixTemporalKey { source: bm_src, target: bm_tgt, lag_bucket: 8 };
    assert_eq!(
        t.temporal_causality.get(&bm_key),
        Some(&1),
        "the bitmap cross-pair must survive the QID exclusion"
    );

    // O: QID is retained — the within-event (bm.x, wikidataQID) co-occurrence
    // pair must be present.
    let o = MatrixTier::rebuild(&log);
    assert!(
        o.co_occurrence.keys().any(|k| {
            k.a.field_path == "wikidataQID" || k.b.field_path == "wikidataQID"
        }),
        "wikidataQID must still contribute to co-occurrence (O)"
    );
}
