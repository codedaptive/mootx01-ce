// codechi:test zit
//! Filters, empty and zero-k searches, refused probes, build and keyed remove.

use super::*;

#[test]
fn model_id_filter_restricts_scan() {
    let mut idx = BruteForceIndex::new();
    let ka = VectorRecordKey::new("item-a", 0, "model-a", "1");
    let kb = VectorRecordKey::new("item-b", 0, "model-b", "1");
    idx.add(ka, engram_payload(&Engram::new(0, 0, 0, 0))).unwrap();
    idx.add(kb, engram_payload(&Engram::new(0xFF, 0, 0, 0))).unwrap();
    let filter = MetadataFilter { model_id: Some("model-a".into()), model_version: None };
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 10, Some(&filter)).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].key.item_id, "item-a");
}

#[test]
fn empty_index_returns_empty() {
    let idx = BruteForceIndex::new();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 5, None).unwrap();
    assert!(hits.is_empty());
}

#[test]
fn k_zero_returns_empty() {
    let mut idx = BruteForceIndex::new();
    idx.add(key("id-1"), engram_payload(&zero_engram())).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 0, None).unwrap();
    assert!(hits.is_empty());
}

#[test]
fn non_binary_probe_returns_error() {
    let idx = BruteForceIndex::new();
    let float_probe = VectorPayload {
        kind: VectorKind::Float32,
        dim: 2,
        bytes: vec![0u8; 8],
        scale: None,
    };
    let res = idx.search(&float_probe, DenseMetric::HAMMING, 1, None);
    assert!(matches!(res, Err(SynapseKitError::InvalidPayload(_))));
}

#[test]
fn build_from_vecs_and_search() {
    let e1 = Engram::new(1, 0, 0, 0);
    let e2 = Engram::new(3, 0, 0, 0);
    let k1 = key("item-1");
    let k2 = key("item-2");
    let vectors = vec![engram_payload(&e1), engram_payload(&e2)];
    let keys = vec![k1.clone(), k2.clone()];
    let mut idx = BruteForceIndex::new();
    idx.build(&vectors, &keys).unwrap();
    let hits = idx.search(&zero_payload(), DenseMetric::HAMMING, 2, None).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].key.item_id, "item-1");
    assert_eq!(hits[0].raw_distance, 1);
    assert_eq!(hits[1].key.item_id, "item-2");
    assert_eq!(hits[1].raw_distance, 2);
}

/// Removing one key of N tombstones exactly that slot and resolves it
/// through the per-item slot map: N keyed removals against an unchanged
/// array build the map once, never scan per call.
#[test]
fn keyed_remove_tombstones_one_slot_via_slot_map() {
    let mut idx = BruteForceIndex::new();
    let n = 50u64;
    for i in 0..n {
        let key = VectorRecordKey::new(format!("item-{i}"), 0, "m", "1");
        idx.add(key, engram_payload(&Engram::new(i, i, i, i))).unwrap();
    }
    // A second vector under item-7 must survive removal of vector 0.
    idx.add(VectorRecordKey::new("item-7", 1, "m", "1"),
        engram_payload(&Engram::new(99, 99, 99, 99))).unwrap();

    for i in [3u64, 7, 20] {
        idx.remove(&VectorRecordKey::new(format!("item-{i}"), 0, "m", "1")).unwrap();
    }
    assert_eq!(idx.slot_map_build_count_for_testing(), 1);
    let dead: Vec<usize> = {
        let arr = idx.array();
        (0..arr.count).filter(|&s| arr.is_tombstoned(s)).collect()
    };
    assert_eq!(dead, vec![3, 7, 20]);
    let live7 = idx.live_keys_for_item("item-7");
    assert_eq!(live7, vec![VectorRecordKey::new("item-7", 1, "m", "1")]);
    // Replacing the array drops the map; the next lookup rebuilds it.
    let snap = idx.array().clone();
    idx.replace_array(snap);
    let _ = idx.live_keys_for_item("item-0");
    assert_eq!(idx.slot_map_build_count_for_testing(), 2);
}
