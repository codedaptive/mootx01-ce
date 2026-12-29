// codechi:test zit
//! Matrix tier cells applied directly: field presence, correlation,
//! co-occurrence, temporal lag buckets and field fit.

use genius_locus_kit::audit::UnifiedAuditValue;
use genius_locus_kit::matrix::{
    MatrixCoOccurKey, MatrixFieldCell, MatrixTemporalKey, MatrixTier, MatrixValueCoord,
};

use super::support::hlc;

#[test]
fn field_presence_counts_set_bits() {
    let mut tier = MatrixTier::new();
    tier.apply_capture(&[("bitmap.adjective".to_string(), 0b1001)], &[], hlc(10), 1);
    tier.apply_capture(&[("bitmap.adjective".to_string(), 0b1001)], &[], hlc(11), 1);
    let bit0 = MatrixFieldCell::new("bitmap.adjective", 0);
    let bit3 = MatrixFieldCell::new("bitmap.adjective", 3);
    let bit1 = MatrixFieldCell::new("bitmap.adjective", 1);
    assert_eq!(tier.field_presence.get(&bit0), Some(&2));
    assert_eq!(tier.field_presence.get(&bit3), Some(&2));
    assert_eq!(tier.field_presence.get(&bit1), None);
    assert_eq!(tier.live_row_count, 2);
    assert!((tier.correlation(&bit0) - 1.0).abs() < 1e-9);
    assert!((tier.correlation(&bit1) - 0.0).abs() < 1e-9);
}

#[test]
fn correlation_derives_from_field_presence() {
    let mut tier = MatrixTier::new();
    tier.apply_capture(&[("bm.x".to_string(), 0b1)], &[], hlc(1), 1);
    tier.apply_capture(&[("bm.x".to_string(), 0b1)], &[], hlc(2), 1);
    tier.apply_capture(&[("bm.x".to_string(), 0b0)], &[], hlc(3), 1);
    let bit0 = MatrixFieldCell::new("bm.x", 0);
    let c = tier.correlation(&bit0);
    assert!((c - 2.0 / 3.0).abs() < 1e-9);
}

#[test]
fn co_occurrence_canonical_symmetric() {
    let mut tier = MatrixTier::new();
    tier.apply_capture(
        &[("bm.a".to_string(), 0b1), ("bm.b".to_string(), 0b10)],
        &[],
        hlc(1),
        1,
    );
    let a = MatrixValueCoord::new("bm.a", UnifiedAuditValue::Bitmap(0b1));
    let b = MatrixValueCoord::new("bm.b", UnifiedAuditValue::Bitmap(0b10));
    let k1 = MatrixCoOccurKey::new(a.clone(), b.clone());
    let k2 = MatrixCoOccurKey::new(b, a);
    assert_eq!(k1, k2);
    assert_eq!(tier.co_occurrence.get(&k1), Some(&1));
    assert_eq!(tier.co_occurrence.len(), 1);
}

#[test]
fn temporal_lag_bucketing() {
    assert_eq!(MatrixTier::lag_bucket_for_minutes(1), 1);
    assert_eq!(MatrixTier::lag_bucket_for_minutes(3), 4);
    assert_eq!(MatrixTier::lag_bucket_for_minutes(9), 16);
    assert_eq!(MatrixTier::lag_bucket_for_minutes(128), 128);

    let mut tier = MatrixTier::new();
    let s = MatrixValueCoord::new("f.x", UnifiedAuditValue::Bitmap(1));
    let t = MatrixValueCoord::new("f.y", UnifiedAuditValue::Bitmap(2));
    tier.apply_temporal_event(s.clone(), t.clone(), 5, 1);
    let key = MatrixTemporalKey {
        source: s.clone(),
        target: t.clone(),
        lag_bucket: 8,
    };
    assert_eq!(tier.temporal_causality.get(&key), Some(&1));
    // Out of window — no effect.
    tier.apply_temporal_event(s, t, 1_000, 1);
    assert_eq!(tier.temporal_causality.len(), 1);
}

/// Field fit separates candidates: the anchor's mass for the values a
/// candidate shares, 0 for a candidate sharing none. Two captures (adjective
/// 0b0011, then 0b0001) give C[bit 0] = 1.0 and C[bit 1] = 0.5. Twin of Swift
/// `fieldFitScoresTheFieldValuesACandidateShares`.
#[test]
fn field_fit_scores_the_field_values_a_candidate_shares() {
    let mut tier = MatrixTier::new();
    tier.apply_capture(&[("adjective".to_string(), 0b0011)], &[], hlc(1), 1);
    tier.apply_capture(&[("adjective".to_string(), 0b0001)], &[], hlc(2), 1);
    let coord = |field: &str, bits: u64| vec![MatrixValueCoord::new(field, UnifiedAuditValue::Bitmap(bits))];
    let anchor = coord("adjective", 0b0011);
    assert!((tier.field_fit(&anchor, &coord("adjective", 0b0011)) - 1.5).abs() < 1e-6);
    assert!((tier.field_fit(&anchor, &coord("adjective", 0b0001)) - 1.0).abs() < 1e-6);
    assert_eq!(tier.field_fit(&anchor, &coord("adjective", 0b0100)), 0.0);
    assert_eq!(tier.field_fit(&anchor, &coord("operational", 0b0011)), 0.0,
        "a shared bit position in a different field is not a shared value");
    assert_eq!(tier.field_fit(&anchor, &[]), 0.0);
    assert_eq!(tier.field_fit(&[], &coord("adjective", 0b0011)), 0.0);
}
