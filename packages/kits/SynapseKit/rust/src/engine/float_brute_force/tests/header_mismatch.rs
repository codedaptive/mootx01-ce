// codechi:test zit
//! Regression: a header/storage mismatch must not panic.

use super::*;

// MARK: - Regression: header/storage mismatch must not panic

/// A resident array whose header claims more bytes than `storage` holds
/// must be REFUSED, not scanned.
///
/// `vector_bytes` slices `storage[start..start + stride]` with no bounds
/// check, so a header that overruns the buffer panics and takes the daemon
/// down. Without the guard in `search`, this test panics instead of
/// failing, which is the signal wanted.
#[test]
fn scan_refuses_header_storage_mismatch() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[1.0_f32, 0.0])], &[key("a")]).unwrap();

    // Same storage, header now claims four slots. Slots 1..3 have no bytes.
    if let Some(arr) = idx.array.as_mut() {
        arr.count = 4;
        arr.keys = vec![key("a"), key("b"), key("c"), key("d")];
    }

    let probe = fp(&[1.0_f32, 0.0]);
    let result = idx.search(&probe, DenseMetric::COSINE, 1, None);
    assert!(
        matches!(result, Err(SynapseKitError::InvalidPayload(_))),
        "a header claiming more slots than storage holds must be refused, not scanned"
    );
}

/// The honest array still scans — the guard must not reject valid input.
#[test]
fn scan_accepts_matching_header() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[0.0_f32, 1.0])],
        &[key("a"), key("b")],
    )
    .unwrap();
    let probe = fp(&[1.0_f32, 0.0]);
    let hits = idx.search(&probe, DenseMetric::COSINE, 2, None).unwrap();
    assert!(!hits.is_empty());
}
