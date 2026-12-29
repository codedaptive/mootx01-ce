// codechi:test zit
//! Refused probes and metrics, k = 0 and absent-key removal.

use super::*;

// ── Error cases ──────────────────────────────────────────────────────────

#[test]
fn non_binary_probe_returns_error() {
    let mih = MIHIndex::new(MIHBandCount::M4);
    let float_probe = VectorPayload {
        kind: VectorKind::Float32, dim: 2,
        bytes: vec![0u8; 8], scale: None,
    };
    assert!(mih.search(&float_probe, DenseMetric::HAMMING, 1, None).is_err());
}

#[test]
fn float_metric_returns_error() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("item-1"), zero_payload()).unwrap();
    assert!(mih.search(&zero_payload(), DenseMetric::COSINE, 1, None).is_err());
}

#[test]
fn k_zero_returns_empty() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("item-1"), zero_payload()).unwrap();
    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 0, None).unwrap();
    assert!(hits.is_empty());
}

#[test]
fn remove_absent_key_is_no_op() {
    let mut mih = MIHIndex::new(MIHBandCount::M4);
    mih.add(key("item-1"), zero_payload()).unwrap();
    mih.remove(&key("no-such-item")).unwrap();
    let hits = mih.search(&zero_payload(), DenseMetric::HAMMING, 1, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "item-1");
}
