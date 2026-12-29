// codechi:test zit
use super::*;

#[test]
fn zero_to_zero_is_zero() {
    let a = Fingerprint256::ZERO;
    let b = Fingerprint256::ZERO;
    assert_eq!(distance(&a, &b, ALL_BLOCKS), 0);
}

#[test]
fn one_bit_difference() {
    let a = Fingerprint256::ZERO;
    let b = Fingerprint256::new(1, 0, 0, 0);
    assert_eq!(distance(&a, &b, ALL_BLOCKS), 1);
}

#[test]
fn maximally_distant() {
    let a = Fingerprint256::ZERO;
    let b = Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(distance(&a, &b, ALL_BLOCKS), 256);
}

#[test]
fn block_restricted_distance() {
    let a = Fingerprint256::ZERO;
    let b = Fingerprint256::new(u64::MAX, 0, 0, 0);
    assert_eq!(distance(&a, &b, BLOCK_0), 64);
    assert_eq!(distance(&a, &b, BLOCK_1), 0);
    assert_eq!(distance(&a, &b, BLOCK_0 | BLOCK_1), 64);
}

fn samples() -> (Fingerprint256, Fingerprint256) {
    (Fingerprint256::new(0xCAFE, 0xBABE, 0xDEAD, 0xBEEF),
     Fingerprint256::new(0, u64::MAX, 0x0F0F0F0F0F0F0F0F, 1))
}

#[test]
fn defined_mask_table() {
    let (a, b) = samples();
    let distances = [0, 11, 53, 64, 31, 42, 84, 95, 12, 23, 65, 76, 43, 54, 96, 107];
    let bits = [
        0x3ff0000000000000u64, 0x3fea800000000000, 0x3fc6000000000000, 0x3fe0000000000000,
        0x3fe0800000000000, 0x3fe5800000000000, 0x3fd6000000000000, 0x3fe02aaaaaaaaaaa,
        0x3fea000000000000, 0x3fea400000000000, 0x3fdf800000000000, 0x3fe3555555555556,
        0x3fe5400000000000, 0x3fe7000000000000, 0x3fe0000000000000, 0x3fe2a00000000000,
    ];
    for mask in 0..16u8 {
        assert_eq!(distance(&a, &b, mask), distances[mask as usize]);
        assert_eq!(similarity(&a, &b, mask).to_bits(), bits[mask as usize]);
    }
}

#[test]
fn undefined_mask_similarity() {
    let (a, b) = samples();
    let masks = [0x1F, 0xFF, 0x13, 0x10, 0xF0];
    let actual: Vec<_> = masks.iter().map(|&m| similarity(&a, &b, m)).collect();
    assert_eq!(actual, [0.58203125, 0.58203125, 0.5, 1.0, 1.0]);
}

#[test]
fn undefined_mask_opposites() {
    let ones = Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(similarity(&Fingerprint256::ZERO, &ones, 0xFF), 0.0);
}

#[test]
fn all_mask_distances() {
    let (a, b) = samples();
    for mask in 0..=u8::MAX {
        assert_eq!(distance(&a, &b, mask), distance(&a, &b, mask & 0x0F));
    }
}

#[test]
fn all_mask_similarities() {
    let (a, b) = samples();
    for mask in 0..=u8::MAX {
        assert_eq!(similarity(&a, &b, mask).to_bits(), similarity(&a, &b, mask & 0x0F).to_bits(), "mask {mask:#04x}");
    }
}

#[test]
fn self_similarity_is_one() {
    let fp = Fingerprint256::new(0xCAFE, 0xBABE, 0xDEAD, 0xBEEF);
    assert_eq!(similarity(&fp, &fp, ALL_BLOCKS), 1.0);
}
