// codechi:test rit
use substrate_kernel::hamming_nn;
use substrate_types::{fingerprint256::Fingerprint256, hamming::ALL_BLOCKS};

#[test]
fn equal_distance_tie_break_by_row_id() {
    let candidates = [
        (5, Fingerprint256::new(0b10000, 0, 0, 0)),
        (3, Fingerprint256::new(0b01000, 0, 0, 0)),
        (1, Fingerprint256::new(0b00001, 0, 0, 0)),
        (4, Fingerprint256::new(0b00100, 0, 0, 0)),
        (2, Fingerprint256::new(0b00010, 0, 0, 0)),
    ];
    let hits = hamming_nn::top_k(&Fingerprint256::ZERO, candidates, 3, ALL_BLOCKS);
    assert_eq!(hits.iter().map(|h| (h.row_id, h.distance)).collect::<Vec<_>>(),
               vec![(1, 1), (2, 1), (3, 1)]);
}

#[test]
fn top_k_huge_k_returns_all_candidates() {
    let candidates = [
        (10, Fingerprint256::new(0b111, 0, 0, 0)),
        (20, Fingerprint256::new(0, 1, 0, 0)),
        (30, Fingerprint256::new(0, 0, 0b1111, 0)),
        (40, Fingerprint256::new(0, 0, 0, 0b11)),
    ];
    let hits = hamming_nn::top_k(&Fingerprint256::ZERO, candidates, usize::MAX, ALL_BLOCKS);
    assert_eq!(hits.iter().map(|h| (h.row_id, h.distance)).collect::<Vec<_>>(),
               vec![(20, 1), (40, 2), (10, 3), (30, 4)]);
}

#[test]
fn deterministic() {
    let candidates = [
        (2, Fingerprint256::new(0b10, 0, 0, 0)),
        (1, Fingerprint256::new(0b01, 0, 0, 0)),
    ];
    let run1 = hamming_nn::top_k(&Fingerprint256::ZERO, candidates, 2, ALL_BLOCKS);
    let run2 = hamming_nn::top_k(&Fingerprint256::ZERO, candidates, 2, ALL_BLOCKS);
    assert_eq!(run1, run2);
    assert_eq!(run1.iter().map(|h| h.row_id).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn primary_sort_distance_secondary_row_id() {
    let candidates = [
        (3, Fingerprint256::new(0b111, 0, 0, 0)),
        (4, Fingerprint256::new(0b011, 0, 0, 0)),
        (2, Fingerprint256::new(0b011, 0, 0, 0)),
        (1, Fingerprint256::new(0b001, 0, 0, 0)),
    ];
    let hits = hamming_nn::top_k(&Fingerprint256::ZERO, candidates, 3, ALL_BLOCKS);
    assert_eq!(hits.iter().map(|h| (h.row_id, h.distance)).collect::<Vec<_>>(),
               vec![(1, 1), (2, 2), (4, 2)]);
}
