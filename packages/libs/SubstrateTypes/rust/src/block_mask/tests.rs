// codechi:test zit
use super::*;

#[test]
fn raw_values_match_hamming_constants() {
    // BlockMask bit-patterns must be identical to the raw u8
    // constants in hamming/block_masks.rs — both encode the same block mask.
    assert_eq!(BlockMask::BLOCK0.bits(), 0b0001);
    assert_eq!(BlockMask::BLOCK1.bits(), 0b0010);
    assert_eq!(BlockMask::BLOCK2.bits(), 0b0100);
    assert_eq!(BlockMask::BLOCK3.bits(), 0b1000);
    assert_eq!(BlockMask::ALL.bits(),    0b1111);
    assert_eq!(BlockMask::NONE.bits(),   0b0000);
}

#[test]
fn block_count_correct() {
    assert_eq!(BlockMask::NONE.block_count(),  0);
    assert_eq!(BlockMask::BLOCK0.block_count(), 1);
    assert_eq!(BlockMask::ALL.block_count(),   4);
    assert_eq!((BlockMask::BLOCK0 | BlockMask::BLOCK2).block_count(), 2);
}

#[test]
fn is_empty_semantics() {
    assert!(BlockMask::NONE.is_empty());
    assert!(!BlockMask::ALL.is_empty());
    assert!(!BlockMask::BLOCK0.is_empty());
}

#[test]
fn contains_semantics() {
    let two_blocks = BlockMask::BLOCK0 | BlockMask::BLOCK1;
    assert!(BlockMask::ALL.contains(two_blocks));
    assert!(two_blocks.contains(BlockMask::BLOCK0));
    assert!(!BlockMask::BLOCK0.contains(BlockMask::BLOCK1));
}

#[test]
fn union_and_intersection() {
    let a = BlockMask::BLOCK0 | BlockMask::BLOCK1;
    let b = BlockMask::BLOCK1 | BlockMask::BLOCK2;
    let expected_union = BlockMask::BLOCK0 | BlockMask::BLOCK1 | BlockMask::BLOCK2;
    assert_eq!(a.union(b), expected_union);
    assert_eq!(a.intersection(b), BlockMask::BLOCK1);
}

#[test]
fn default_is_none() {
    // Default derives to 0 (NONE) — no accidental block selection.
    assert_eq!(BlockMask::default(), BlockMask::NONE);
}

#[test]
fn bitor_assign_accumulates() {
    let mut m = BlockMask::NONE;
    m |= BlockMask::BLOCK0;
    m |= BlockMask::BLOCK3;
    assert_eq!(m, BlockMask::BLOCK0 | BlockMask::BLOCK3);
}

#[test]
fn passes_to_hamming_distance() {
    // BlockMask::bits() is a drop-in for the raw u8 hamming API:
    // same bit pattern, same computation.
    use crate::hamming;
    use crate::fingerprint256::Fingerprint256;
    let a = Fingerprint256::ZERO;
    let b = Fingerprint256::new(u64::MAX, 0, 0, 0);
    // Block0 only: 64 differing bits.
    assert_eq!(hamming::distance(&a, &b, BlockMask::BLOCK0.bits()), 64);
    // Block1 only: 0 differing bits (block1 is identical for this pair).
    assert_eq!(hamming::distance(&a, &b, BlockMask::BLOCK1.bits()), 0);
    // All blocks: 64 (only block0 differs).
    assert_eq!(hamming::distance(&a, &b, BlockMask::ALL.bits()), 64);
}
