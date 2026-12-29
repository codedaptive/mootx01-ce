// codechi:test zit
use super::*;

use super::support::{NOW, all, capture, coord_with_parent};

// CK-CN-1: three similar memories and one unrelated memory. The unrelated
// drawer is flagged as the odd-one-out.
#[test]
fn ck_cn1_unrelated_memory_is_flagged() {
    let (coord, h) = coord_with_parent();
    capture(&coord, &h, "the quick brown fox jumps over the lazy dog");
    capture(&coord, &h, "the quick brown fox runs past the lazy dog");
    capture(&coord, &h, "a quick brown fox and a lazy dog");
    let odd = capture(&coord, &h, "zzz qqq vvv mmm kkk www");

    // threshold 1.5 sits in the gap: with n=4 the stark low outlier reaches
    // z ≈ -1.73, while a coherent set's small spread cannot exceed it.
    let out = run_contradiction(&coord, &h, all(), 1.5, NOW).expect("contradiction");
    assert_eq!(out.considered, 4);
    assert!(
        out.outliers.contains(&odd),
        "the unrelated memory is the odd-one-out: {:?}",
        out.outliers
    );
}

// CK-CN-2: a coherent set (identical content ⇒ uniform cohesion, zero
// spread) has no contradictions — the anomaly scan's zero-spread guard.
#[test]
fn ck_cn2_coherent_set_no_outliers() {
    let (coord, h) = coord_with_parent();
    capture(&coord, &h, "the quick brown fox jumps");
    capture(&coord, &h, "the quick brown fox jumps");
    capture(&coord, &h, "the quick brown fox jumps");
    let out = run_contradiction(&coord, &h, all(), 1.5, NOW).expect("contradiction");
    assert!(
        out.outliers.is_empty(),
        "a coherent set has no odd-one-out: {:?}",
        out.outliers
    );
}
