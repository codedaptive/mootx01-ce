// codechi:test zit
//! Refused probes, metrics and vectors, and the item-id tie-break.

use super::*;

// MARK: - Errors

#[test]
fn search_rejects_binary_probe() {
    let idx = FloatBruteForceIndex::new();
    let binary_payload = VectorPayload {
        kind: VectorKind::Binary,
        dim: 256,
        bytes: vec![0u8; 32],
        scale: None,
    };
    assert!(idx.search(&binary_payload, DenseMetric::COSINE, 1, None).is_err());
}

#[test]
fn search_rejects_binary_metric() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[1.0_f32, 0.0])], &[key("a")]).unwrap();
    assert!(idx.search(&fp(&[1.0, 0.0]), DenseMetric::HAMMING, 1, None).is_err());
}

#[test]
fn search_rejects_dim_mismatch() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[1.0_f32, 0.0, 0.0])], &[key("a")]).unwrap(); // dim=3
    assert!(idx.search(&fp(&[1.0_f32, 0.0]), DenseMetric::COSINE, 1, None).is_err()); // dim=2
}

#[test]
fn add_rejects_binary_vector() {
    let mut idx = FloatBruteForceIndex::new();
    let binary_payload = VectorPayload {
        kind: VectorKind::Binary,
        dim: 256,
        bytes: vec![0u8; 32],
        scale: None,
    };
    assert!(idx.add(key("x"), binary_payload).is_err());
}

// A second add whose byte count differs from the established
// stride must return Err rather than silently corrupting the flat storage
// buffer and causing an out-of-bounds slice on the next search.
#[test]
fn add_rejects_mixed_dimension_vector() {
    let mut idx = FloatBruteForceIndex::new();
    // First add: establishes stride = 8 bytes (2 floats × 4).
    idx.add(key("first"), fp(&[1.0_f32, 0.0])).unwrap();
    // Second add with wrong dimension: 3 floats × 4 = 12 bytes.
    let wrong_dim = VectorPayload {
        kind: VectorKind::Float32,
        dim: 3,
        bytes: vec![0u8; 12],
        scale: None,
    };
    let result = idx.add(key("second"), wrong_dim);
    assert!(result.is_err(), "expected Err for mixed-dimension add, got Ok");
    // The error must be InvalidPayload (not some other variant).
    assert!(
        matches!(result.unwrap_err(), SynapseKitError::InvalidPayload(_)),
        "expected InvalidPayload error variant"
    );
}

// MARK: - Tie-break

#[test]
fn tie_break_by_item_id_ascending() {
    let mut idx = FloatBruteForceIndex::new();
    let v = vec![1.0_f32, 0.0];
    // Three identical vectors — all equidistant from probe.
    idx.build(
        &[fp(&v), fp(&v), fp(&v)],
        &[key("zzz"), key("aaa"), key("mmm")],
    )
    .unwrap();
    let results = idx
        .search(&fp(&v), DenseMetric::COSINE, 3, None)
        .unwrap();
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].key.item_id, "aaa");
    assert_eq!(results[1].key.item_id, "mmm");
    assert_eq!(results[2].key.item_id, "zzz");
}
