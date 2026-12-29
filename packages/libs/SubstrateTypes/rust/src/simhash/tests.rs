// codechi:test zit
use super::*;
use crate::hyperplane::HyperplaneFamily;

#[test]
fn determinism() {
    let seed = [0x5Au8; 32];
    let h0 = HyperplaneFamily::generate(&seed, 0, 192, 1.0);
    let v: Vec<u64> = vec![0x12345, 0x67890, 0xABCDEF];
    let a = block(&v, &h0);
    let b = block(&v, &h0);
    assert_eq!(a, b);
}

#[test]
fn fingerprint_assembles_four_blocks() {
    let seed = [0x11u8; 32];
    let families = HyperplaneFamily::block_families(&seed, 1.0);
    let fp = fingerprint(&[1, 2, 3], &[4], &[5], &[6], &families);
    // Each block is computed by the canonical block function.
    assert_eq!(fp.block0, block(&[1, 2, 3], &families[0]));
    assert_eq!(fp.block1, block(&[4], &families[1]));
    assert_eq!(fp.block2, block(&[5], &families[2]));
    assert_eq!(fp.block3, block(&[6], &families[3]));
}

#[test]
fn block3_layout_roundtrip() {
    let v = channel_source_input(5, 2, 1, 32, 0xAB, 0x12345678);
    // bits 0..6 = 5
    assert_eq!(v[0] & 0x3F, 5);
    // bits 6..12 = 2
    assert_eq!((v[0] >> 6) & 0x3F, 2);
    // bits 18..24 = 32
    assert_eq!((v[0] >> 18) & 0x3F, 32);
}
