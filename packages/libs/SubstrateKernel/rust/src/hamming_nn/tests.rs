// codechi:test rit
// hamming_nn/tests.rs: unit tests of top_k and initial_heap_capacity.
use super::*;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hamming::ALL_BLOCKS;

#[test]
fn top_one_finds_self() {
    let anchor = Fingerprint256::new(0xCAFE, 0xBABE, 0xDEAD, 0xBEEF);
    let id_self: u128 = 1;
    let id_other: u128 = 2;
    let candidates = vec![
        (id_self, anchor),
        (id_other, Fingerprint256::new(0, 0, 0, 0)),
    ];
    let hits = top_k(&anchor, candidates, 1, ALL_BLOCKS);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].row_id, id_self);
    assert_eq!(hits[0].distance, 0);
}

#[test]
fn top_k_returns_sorted_ascending() {
    let anchor = Fingerprint256::ZERO;
    let candidates: Vec<(u128, Fingerprint256)> = vec![
        (1, Fingerprint256::new(0xFF, 0, 0, 0)),                  // dist 8
        (2, Fingerprint256::new(0x1, 0, 0, 0)),                   // dist 1
        (3, Fingerprint256::new(0x7, 0, 0, 0)),                   // dist 3
        (4, Fingerprint256::new(0xFFFF, 0, 0, 0)),                // dist 16
    ];
    let hits = top_k(&anchor, candidates, 3, ALL_BLOCKS);
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].distance, 1);
    assert_eq!(hits[1].distance, 3);
    assert_eq!(hits[2].distance, 8);
}

#[test]
fn initial_heap_capacity_is_bounded_by_candidate_lower_bound() {
    assert_eq!(initial_heap_capacity(usize::MAX, 3), 3);
    assert_eq!(initial_heap_capacity(2, 10), 2);
    assert_eq!(initial_heap_capacity(5, 0), 0);
    assert_eq!(initial_heap_capacity(4, 4), 4);
}

#[test]
fn top_k_reserves_by_candidate_count_not_k() {
    let anchor = Fingerprint256::ZERO;
    let candidates: Vec<(u128, Fingerprint256)> = vec![
        (10, Fingerprint256::new(0x3, 0, 0, 0)), // dist 2
        (20, Fingerprint256::new(0x1, 0, 0, 0)), // dist 1
        (30, Fingerprint256::new(0xF, 0, 0, 0)), // dist 4
        (40, Fingerprint256::new(0x7, 0, 0, 0)), // dist 3
    ];
    let k = 1usize << 20;
    let hits = top_k(&anchor, candidates, k, ALL_BLOCKS);
    let pairs: Vec<(u128, u32)> = hits.iter().map(|h| (h.row_id, h.distance)).collect();
    assert_eq!(pairs, vec![(20, 1), (10, 2), (40, 3), (30, 4)]);
    // into_sorted_vec keeps the heap's buffer, so the result's capacity is
    // the reservation; reverting the call to with_capacity(k) makes it
    // >= 1 << 20, so this fails.
    assert!(hits.capacity() < 1 << 20);
}
