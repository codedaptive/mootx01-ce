// codechi:test zit
use super::*;
use crate::row::RowId;
use crate::fingerprint256::Fingerprint256;
use crate::hlc::HLC;
use crate::lattice_anchor::LatticeAnchor;

// --- RecallScore ---

#[test]
fn recall_score_fields() {
    let rs = RecallScore::new(RowId(42), 0.75);
    assert_eq!(rs.row_id, RowId(42));
    assert!((rs.score - 0.75).abs() < 1e-7);
}

#[test]
fn recall_score_equality() {
    let a = RecallScore::new(RowId(1), 0.5);
    let b = RecallScore::new(RowId(1), 0.5);
    assert_eq!(a, b);
    let c = RecallScore::new(RowId(2), 0.5);
    assert_ne!(a, c);
}

// --- DistanceBreakdown ---

#[test]
fn distance_breakdown_zero_constant() {
    let z = DistanceBreakdown::ZERO;
    assert_eq!(z.lattice_contribution, 0.0);
    assert_eq!(z.fingerprint_contribution, 0.0);
    assert_eq!(z.temporal_contribution, 0.0);
    assert_eq!(z.bitmap_contribution, 0.0);
}

#[test]
fn distance_breakdown_new() {
    let db = DistanceBreakdown::new(0.1, 0.2, 0.3, 0.4);
    assert!((db.lattice_contribution     - 0.1).abs() < 1e-7);
    assert!((db.fingerprint_contribution - 0.2).abs() < 1e-7);
    assert!((db.temporal_contribution    - 0.3).abs() < 1e-7);
    assert!((db.bitmap_contribution      - 0.4).abs() < 1e-7);
}

#[test]
fn distance_breakdown_default_is_zero() {
    let d: DistanceBreakdown = Default::default();
    assert_eq!(d, DistanceBreakdown::ZERO);
}

// --- RecallResult ---

#[test]
fn recall_result_rows_empty() {
    let rr = RecallResult::simple(vec![], "hamming");
    assert!(rr.rows.is_empty());
    assert_eq!(rr.primitive_name, "hamming");
    assert!(rr.confidence_interval.is_none());
    assert_eq!(rr.breakdown, DistanceBreakdown::ZERO);
}

#[test]
fn recall_result_with_breakdown_and_ci() {
    let rows = vec![
        RecallScore::new(RowId(1), 0.9),
        RecallScore::new(RowId(2), 0.7),
    ];
    let bd = DistanceBreakdown::new(0.25, 0.50, 0.15, 0.10);
    let rr = RecallResult::new(rows, bd, Some((0.6, 1.0)), "hybrid");
    assert_eq!(rr.rows.len(), 2);
    assert_eq!(rr.primitive_name, "hybrid");
    let ci = rr.confidence_interval.unwrap();
    assert!((ci.0 - 0.6).abs() < 1e-7);
    assert!((ci.1 - 1.0).abs() < 1e-7);
    assert!((rr.breakdown.fingerprint_contribution - 0.50).abs() < 1e-7);
}

// --- RowProjection ---

#[test]
fn row_projection_fields() {
    let hlc = HLC::new(1_000_000, 0, 1);
    let fp  = Fingerprint256::ZERO;
    let lat = LatticeAnchor::udc("632.5");
    let rp  = RowProjection::new(
        RowId(99),
        hlc,
        fp,
        lat,
        (0xAA, 0xBB, 0xCC),
        0, // RowState::active
    );
    assert_eq!(rp.row_id, RowId(99));
    assert_eq!(rp.capture_hlc, hlc);
    assert_eq!(rp.fingerprint, fp);
    assert_eq!(rp.lattice, lat);
    assert_eq!(rp.bitmaps, (0xAA, 0xBB, 0xCC));
    assert_eq!(rp.row_state, 0);
}
