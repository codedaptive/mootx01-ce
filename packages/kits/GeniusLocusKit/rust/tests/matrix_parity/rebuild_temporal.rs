// codechi:test rit
//! rebuild_temporal conformance: population, idempotence, the window and
//! null after-values.
//! Past 150 lines: its three rebuild_temporal tests are one behaviour, just over the limit.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb,
};
use genius_locus_kit::matrix::{MatrixTemporalKey, MatrixTier, MatrixValueCoord};

use super::support::capture;

// MARK: - rebuild_temporal conformance
//
// These tests mirror the Swift conformance tests in:
//   StandingSignalsTests.rebuildTemporalPopulatesAndIsIdempotent
//   RecallDirectorAdaptiveLambdaTests.rebuildTemporalWiresThroughRecallScoring
//
// The fixture: two captures 5 minutes apart on different fields.
// Expected outcome: one T-matrix cell at lag bucket 8 (5 min → bucket 8),
// and temporal_watermark_hlc advanced past HLC::ZERO.


/// Mirrors Swift StandingSignalsTests.rebuildTemporalPopulatesAndIsIdempotent.
///
/// Two captures on different fields, 5 minutes apart (300_000 ms).
/// After rebuild_temporal:
///   - temporal_causality must be non-empty (the pair was within window).
///   - temporal_watermark_hlc must be the HLC of the later entry.
///   - A second rebuild_temporal on the same log must produce bit-identical
///     temporal_causality and the same watermark (idempotent).
#[test]
fn rebuild_temporal_populates_t_and_is_idempotent() {
    let h0 = HLC::new(0, 0, 1);
    let h1 = HLC::new(300_000, 0, 1); // 5 minutes = 300_000 ms

    let row_a = EntryUUID([0xAA; 16]);
    let row_b = EntryUUID([0xBB; 16]);

    let mut log = UnifiedAuditLog::new();
    // Entry 0: capture on field "f.src" with bitmap value 1 at t=0.
    log.add(capture(row_a, "f.src", UnifiedAuditValue::Bitmap(1), h0));
    // Entry 1: capture on field "f.tgt" with bitmap value 2 at t+5min.
    log.add(capture(row_b, "f.tgt", UnifiedAuditValue::Bitmap(2), h1));

    let tier1 = MatrixTier::rebuild_temporal(&log);

    // temporal_watermark_hlc must advance past HLC::ZERO.
    assert!(
        tier1.temporal_watermark_hlc > HLC::ZERO,
        "rebuild_temporal must advance temporal_watermark_hlc past ZERO; got {:?}",
        tier1.temporal_watermark_hlc
    );
    // Watermark is the HLC of the last entry processed.
    assert_eq!(
        tier1.temporal_watermark_hlc, h1,
        "temporal_watermark_hlc must equal HLC of last entry"
    );

    // T must be non-empty: the two captures are within the 256-minute window.
    assert!(
        !tier1.temporal_causality.is_empty(),
        "temporal_causality must be non-empty for entries within window"
    );

    // 5 minutes → lag bucket 8 (smallest bucket >= 5 in {1,2,4,8,...}).
    let src = MatrixValueCoord::new("f.src", UnifiedAuditValue::Bitmap(1));
    let tgt = MatrixValueCoord::new("f.tgt", UnifiedAuditValue::Bitmap(2));
    let key = MatrixTemporalKey {
        source: src,
        target: tgt,
        lag_bucket: 8,
    };
    assert_eq!(
        tier1.temporal_causality.get(&key),
        Some(&1),
        "T cell (f.src→f.tgt, bucket=8) must equal 1"
    );

    // Idempotence: rebuilding from the same log twice gives identical T cells
    // and the same watermark.
    let tier2 = MatrixTier::rebuild_temporal(&log);
    assert_eq!(
        tier2.temporal_watermark_hlc, tier1.temporal_watermark_hlc,
        "rebuild_temporal is deterministic: watermark must match on second rebuild"
    );
    assert_eq!(
        tier2.temporal_causality, tier1.temporal_causality,
        "rebuild_temporal is deterministic: T cells must be bit-identical on second rebuild"
    );
}

/// Mirrors the out-of-window case in StandingSignalsTests and the fold
/// unit tests: two captures > 256 minutes apart produce no T pairs.
#[test]
fn rebuild_temporal_ignores_entries_outside_window() {
    let h0 = HLC::new(0, 0, 1);
    // 257 minutes = 257 * 60_000 ms = 15_420_000 ms — past the 256-minute cap.
    let h1 = HLC::new(257 * 60_000, 0, 1);

    let row_a = EntryUUID([0xCC; 16]);
    let row_b = EntryUUID([0xDD; 16]);

    let mut log = UnifiedAuditLog::new();
    log.add(capture(row_a, "f.src", UnifiedAuditValue::Bitmap(1), h0));
    log.add(capture(row_b, "f.tgt", UnifiedAuditValue::Bitmap(2), h1));

    let tier = MatrixTier::rebuild_temporal(&log);

    // Watermark still advances (the entries were processed, just produced no pairs).
    assert_eq!(tier.temporal_watermark_hlc, h1);
    // T is empty — no pair within window.
    assert!(
        tier.temporal_causality.is_empty(),
        "temporal_causality must be empty when entries are outside the window"
    );
}

/// Null after-value contributes no coordinate per the Swift reference comment:
/// "Null after-value contributes no coordinate; the entry advances the
/// watermark but generates no T pairs."
#[test]
fn rebuild_temporal_null_value_advances_watermark_but_generates_no_pairs() {
    let h0 = HLC::new(0, 0, 1);
    let h1 = HLC::new(60_000, 0, 1); // 1 minute apart

    let row_a = EntryUUID([0xEE; 16]);
    let row_b = EntryUUID([0xFF; 16]);

    let mut log = UnifiedAuditLog::new();
    // First entry has null after-value — contributes no coord.
    log.add(UnifiedAuditEntry::new(
        AuditTier::Locus,
        h0,
        UnifiedAuditVerb::Capture,
        row_a,
        "f.src".to_string(),
        UnifiedAuditValue::Null,
        UnifiedAuditValue::Null,
        None,
    ));
    // Second entry has a real value.
    log.add(capture(row_b, "f.tgt", UnifiedAuditValue::Bitmap(3), h1));

    let tier = MatrixTier::rebuild_temporal(&log);

    // Watermark advances to the last entry.
    assert_eq!(tier.temporal_watermark_hlc, h1);
    // No pairs because the first entry had null after-value → no coord → no source.
    assert!(
        tier.temporal_causality.is_empty(),
        "null after-value must not generate T pairs"
    );
}
