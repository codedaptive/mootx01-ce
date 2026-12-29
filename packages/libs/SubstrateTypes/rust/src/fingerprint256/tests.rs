// codechi:test zit
// Over 150 lines: fingerprint256's whole test module, kept in one file so test IDs stay fingerprint256::tests::<name>.

use super::*;

/// Twin of `fingerprintJsonRoundTrip` in Fingerprint256CombinatorsTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn fingerprint_json_round_trip() {
    let fingerprint = Fingerprint256::new(1, 2, 3, u64::MAX);
    let wire = serde_json::to_string(&fingerprint).unwrap();
    assert_eq!(wire, r#"{"block0":1,"block1":2,"block2":3,"block3":18446744073709551615}"#);
    assert_eq!(serde_json::from_str::<Fingerprint256>(&wire).unwrap(), fingerprint);
}

/// Twin of `unionIsIdempotentWithZeroIdentity` in Fingerprint256CombinatorsTests.swift.
#[test]
fn union_is_idempotent_with_zero_identity() {
    for x in [
        Fingerprint256::new(0x0F, 0, 0xFF00, 1 << 63),
        Fingerprint256::new(u64::MAX, 1, 0, 0x5555555555555555),
    ] {
        assert_eq!(x.zip4(&x, |a, b| a | b), x);
        assert_eq!(x.zip4(&Fingerprint256::ZERO, |a, b| a | b), x);
        assert_eq!(Fingerprint256::ZERO.zip4(&x, |a, b| a | b), x);
    }
}

#[test]
fn zero_wire_bytes_all_zero() {
    let wire = Fingerprint256::ZERO.wire_bytes();
    assert_eq!(wire, [0u8; 32]);
}

#[test]
fn bit_zero_in_block_zero() {
    let fp = Fingerprint256::new(1, 0, 0, 0);
    assert!(fp.bit(0));
    assert!(!fp.bit(1));
}

#[test]
fn bit_zero_in_block_one() {
    let fp = Fingerprint256::new(0, 1, 0, 0);
    assert!(fp.bit(64));
    assert!(!fp.bit(63));
}

#[test]
fn round_trip_wire_bytes() {
    let fp = Fingerprint256::new(0xDEAD_BEEF, 0xCAFE_F00D, 0x1234, 0x5678);
    let wire = fp.wire_bytes();
    let back = Fingerprint256::from_wire_bytes(&wire).unwrap();
    assert_eq!(fp, back);
}

#[test]
fn wire_bytes_wrong_length_throws() {
    assert_eq!(
        Fingerprint256::from_wire_bytes(&[0u8; 31]),
        Err(Fingerprint256Error::InvalidWireLength(31)),
    );
}

// ──────────────────────────────────────────────────────────
// Block combinator tests
//
// ──────────────────────────────────────────────────────────

fn sample_a() -> Fingerprint256 {
    Fingerprint256::new(0xFF00, 0x0F00, 0x00FF, 0xF0F0)
}

fn sample_b() -> Fingerprint256 {
    Fingerprint256::new(0x0FF0, 0xFF00, 0x0FF0, 0x0F0F)
}

#[test]
fn zip4_or_is_blockwise_or() {
    let a = sample_a();
    let b = sample_b();
    let r = a.zip4(&b, |x, y| x | y);
    assert_eq!(r.block0, a.block0 | b.block0);
    assert_eq!(r.block1, a.block1 | b.block1);
    assert_eq!(r.block2, a.block2 | b.block2);
    assert_eq!(r.block3, a.block3 | b.block3);
}

#[test]
fn zip4_xor_is_blockwise_xor() {
    let a = sample_a();
    let b = sample_b();
    let r = a.zip4(&b, |x, y| x ^ y);
    assert_eq!(r.block0, a.block0 ^ b.block0);
    assert_eq!(r.block1, a.block1 ^ b.block1);
    assert_eq!(r.block2, a.block2 ^ b.block2);
    assert_eq!(r.block3, a.block3 ^ b.block3);
}

#[test]
fn zip4_and_is_blockwise_and() {
    let a = sample_a();
    let b = sample_b();
    let r = a.zip4(&b, |x, y| x & y);
    assert_eq!(r.block0, a.block0 & b.block0);
    assert_eq!(r.block1, a.block1 & b.block1);
    assert_eq!(r.block2, a.block2 & b.block2);
    assert_eq!(r.block3, a.block3 & b.block3);
}

#[test]
fn reduce4_or_empty_is_zero() {
    let r = Fingerprint256::reduce4(std::iter::empty(), |x, y| x | y);
    assert_eq!(r, Fingerprint256::ZERO);
}

#[test]
fn reduce4_or_multiple_is_blockwise_or() {
    let a = sample_a();
    let b = sample_b();
    let c = Fingerprint256::new(1, 2, 4, 8);
    let r = Fingerprint256::reduce4(vec![a, b, c], |x, y| x | y);
    assert_eq!(r.block0, a.block0 | b.block0 | c.block0);
    assert_eq!(r.block1, a.block1 | b.block1 | c.block1);
    assert_eq!(r.block2, a.block2 | b.block2 | c.block2);
    assert_eq!(r.block3, a.block3 | b.block3 | c.block3);
}

#[test]
fn map4_complement_inverts_all_blocks() {
    let a = sample_a();
    let r = a.map4(|x| !x);
    assert_eq!(r.block0, !a.block0);
    assert_eq!(r.block1, !a.block1);
    assert_eq!(r.block2, !a.block2);
    assert_eq!(r.block3, !a.block3);
}

#[test]
fn popcount_zero_is_zero() {
    assert_eq!(Fingerprint256::ZERO.popcount(), 0);
}

#[test]
fn popcount_all_ones_is_256() {
    let all_ones = Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(all_ones.popcount(), 256);
}

#[test]
fn popcount_sums_across_blocks() {
    let a = sample_a();
    let expected = a.block0.count_ones()
        + a.block1.count_ones()
        + a.block2.count_ones()
        + a.block3.count_ones();
    assert_eq!(a.popcount(), expected);
}

#[test]
fn hamming_via_zip4_popcount() {
    let a = sample_a();
    let b = sample_b();
    let via_combinators = a.zip4(&b, |x, y| x ^ y).popcount();
    let direct = (a.block0 ^ b.block0).count_ones()
        + (a.block1 ^ b.block1).count_ones()
        + (a.block2 ^ b.block2).count_ones()
        + (a.block3 ^ b.block3).count_ones();
    assert_eq!(via_combinators, direct);
}

#[test]
fn zip4_batch_pairwise() {
    let a = sample_a();
    let b = sample_b();
    let out = zip4_batch(&[a, b], &[b, a], |x, y| x | y);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], a.zip4(&b, |x, y| x | y));
    assert_eq!(out[1], b.zip4(&a, |x, y| x | y));
}

#[test]
fn map4_batch_per_element() {
    let a = sample_a();
    let b = sample_b();
    let out = map4_batch(&[a, b], |x| !x);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], a.map4(|x| !x));
    assert_eq!(out[1], b.map4(|x| !x));
}
