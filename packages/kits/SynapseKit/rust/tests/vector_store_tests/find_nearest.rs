// codechi:test rit
//! find_nearest: k results sorted by distance, k past the corpus, empty store, item
//! ids, the vec_hash tiebreak.

use super::*;

#[test]
fn find_nearest_returns_k_results_sorted_by_distance_ascending() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let probe = Engram::new(0, 0, 0, 0);

    let matches = store
        .find_nearest(&probe, "minilm", 2)
        .expect("find_nearest");
    assert_eq!(matches.len(), 2);
    let ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(ids, vec!["alpha-doc", "bravo-doc"]);
    let distances: Vec<i32> = matches.iter().map(|m| m.distance).collect();
    assert_eq!(distances, vec![1, 2]);
    for i in 1..matches.len() {
        assert!(matches[i - 1].distance <= matches[i].distance);
    }
}

#[test]
fn find_nearest_with_k_larger_than_corpus_returns_all_rows() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let probe = Engram::new(0, 0, 0, 0);

    let matches = store
        .find_nearest(&probe, "minilm", 10)
        .expect("find_nearest");
    assert_eq!(matches.len(), 4);
    let ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(ids, vec!["alpha-doc", "bravo-doc", "charlie-doc", "delta-doc"]);
    let distances: Vec<i32> = matches.iter().map(|m| m.distance).collect();
    assert_eq!(distances, vec![1, 2, 3, 4]);
}

#[test]
fn find_nearest_on_empty_store_returns_empty() {
    let store = fresh_store();
    let probe = Engram::new(0xFFFF, 0, 0, 0);
    let matches = store
        .find_nearest(&probe, "minilm", 5)
        .expect("find_nearest");
    assert!(matches.is_empty());
}

#[test]
fn find_nearest_indices_map_to_correct_item_ids() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let probe = Engram::new(0, 0, 0, 0);

    let matches = store
        .find_nearest(&probe, "minilm", 4)
        .expect("find_nearest");
    assert_eq!(matches.len(), 4);
    for m in &matches {
        let stored = store
            .get_vector(&m.item_id, "minilm")
            .expect("get_vector")
            .expect("row must exist");
        let computed = engram_lib::EngramLib::distance(&probe, &stored);
        assert_eq!(
            m.distance as u32, computed,
            "item {}: distance mismatch", m.item_id
        );
        assert_eq!(m.model_id, "minilm");
    }
}

/// SPEC B-6: equal-distance ties order by vec_hash — the FNV-1a content
/// hash of the payload bytes — so the order is identical across estate
/// provisionings regardless of which item drew which id. item_id remains
/// the final backstop for byte-identical payloads (see the engine tests).
#[test]
fn find_nearest_equal_distance_tiebreak_by_vec_hash() {
    let store = fresh_store();
    // Two items with the same Hamming distance from the zero probe.
    // Both have popcount 1: bit 0 vs bit 1 — different content.
    let e_yyy = Engram::new(0x1, 0, 0, 0);
    let e_aaa = Engram::new(0x2, 0, 0, 0);
    store.add_vector("yyy-item", &e_yyy, "m", "1", FILED_AT_1).unwrap();
    store.add_vector("aaa-item", &e_aaa, "m", "1", FILED_AT_1).unwrap();
    let probe = Engram::new(0, 0, 0, 0);
    let matches = store.find_nearest(&probe, "m", 2).unwrap();
    assert_eq!(matches.len(), 2);
    // Derive the expected winner from the content hashes alone (the same
    // FNV-1a the engines use; constants pinned by fnv1a64_golden_pin).
    fn fnv(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &b in bytes { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
        h
    }
    let first = if fnv(&e_yyy.wire_bytes()) < fnv(&e_aaa.wire_bytes()) {
        "yyy-item"
    } else {
        "aaa-item"
    };
    assert_eq!(matches[0].item_id, first);
    assert_ne!(matches[1].item_id, first);
}
