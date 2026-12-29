// codechi:test rit
//! Rebuild from the audit log equals incremental capture; calibration and
//! NMF delegate to the substrate.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{EntryUUID, UnifiedAuditLog, UnifiedAuditValue};
use genius_locus_kit::matrix::{
    MatrixCalibrationOutcome, MatrixCalibrationRegistry, MatrixNMF, MatrixTier,
};

use super::support::{capture, hlc};

#[test]
fn rebuild_from_audit_log_equals_incremental() {
    let row_a = EntryUUID([1; 16]);
    let row_b = EntryUUID([2; 16]);
    // Type alias for clarity — suppresses the type_complexity lint for this capture bundle.
    #[allow(clippy::type_complexity)]
    let captures: Vec<(EntryUUID, Vec<(String, u64)>, HLC)> = vec![
        (
            row_a,
            vec![("bm.alpha".into(), 0b101), ("bm.beta".into(), 0b10)],
            hlc(100),
        ),
        (
            row_b,
            vec![("bm.alpha".into(), 0b100), ("bm.beta".into(), 0b11)],
            hlc(200),
        ),
    ];

    let mut incremental = MatrixTier::new();
    for (_row, fields, h) in &captures {
        incremental.apply_capture(fields, &[], *h, 1);
    }

    let mut log = UnifiedAuditLog::new();
    for (row, fields, h) in &captures {
        for (path, bm) in fields {
            log.add(capture(*row, path, UnifiedAuditValue::Bitmap(*bm), *h));
        }
    }

    let rebuilt = MatrixTier::rebuild(&log);
    assert_eq!(rebuilt.live_row_count, incremental.live_row_count);
    assert_eq!(rebuilt.field_presence, incremental.field_presence);
    assert_eq!(rebuilt.co_occurrence, incremental.co_occurrence);
}

#[test]
fn calibration_deflates_overconfidence() {
    let mut registry = MatrixCalibrationRegistry::new();
    for _ in 0..4 {
        registry.record("test.model", 0.82, MatrixCalibrationOutcome::Failure);
    }
    registry.record("test.model", 0.82, MatrixCalibrationOutcome::Success);
    let cal = registry.calibrate("test.model", 0.82);
    assert!((cal - 0.2).abs() < 1e-5, "got {cal}");
    let pass_through = registry.calibrate("unknown", 0.5);
    assert!((pass_through - 0.5).abs() < 1e-9);
}

#[test]
fn nmf_approximates_input_matrix() {
    // MatrixNMF delegates to the canonical substrate NMFAlternatingLeastSquares
    // (f32, RMS error). For a perfect rank-1 input the RMS error converges to 0.0.
    // tolerance is f32 (the substrate canonical tolerance type).
    let o: [f64; 9] = [1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 3.0, 6.0, 9.0];
    let f = MatrixNMF::factorize(&o, 3, 3, 1, 0xDEADBEEFCAFEBABE, 200, 1e-9_f32);
    assert!(
        f.reconstruction_error < 1e-3,
        "RMS err {} (canonical f32 substrate NMF)",
        f.reconstruction_error
    );
    assert_eq!(f.loadings_for_row(0).len(), 1);
}

#[test]
fn nmf_deterministic_across_runs() {
    // Two calls with the same seed produce bit-identical f32 W and H
    // via the canonical substrate NMFAlternatingLeastSquares.
    let o: [f64; 4] = [1.0, 2.0, 3.0, 4.0];
    let a = MatrixNMF::factorize(&o, 2, 2, 2, 42, 20, 1e-4_f32);
    let b = MatrixNMF::factorize(&o, 2, 2, 2, 42, 20, 1e-4_f32);
    assert_eq!(a.w, b.w);
    assert_eq!(a.h, b.h);
}
