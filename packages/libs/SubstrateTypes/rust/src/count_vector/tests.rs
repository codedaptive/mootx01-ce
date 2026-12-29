// codechi:test zit
// Over 150 lines: count_vector's whole test module, kept in one file so test IDs stay count_vector::tests::<name>.

use super::*;

fn fingerprints(seed: u64, count: usize) -> Vec<Fingerprint256> {
    let mut state = seed.wrapping_add(0x9E3779B97F4A7C15);
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    (0..count)
        .map(|_| Fingerprint256::new(next(), next(), next(), next()))
        .collect()
}

fn with_bits(bits: &[usize]) -> Fingerprint256 {
    let mut blocks = [0u64; 4];
    for &b in bits {
        blocks[b / 64] |= 1u64 << (b % 64);
    }
    Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3])
}

/// Twin of `countVectorWireShape` in CountVector256Tests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn count_vector_wire_shape() {
    let v = CountVector256::fold(&[with_bits(&[0, 5]), with_bits(&[0, 255])]);
    let wire = serde_json::to_value(&v).unwrap();
    let object = wire.as_object().unwrap();
    assert_eq!(object.len(), 2);
    assert!(object.contains_key("counts"));
    assert_eq!(object.get("n"), Some(&serde_json::json!(2)));
    let counts = wire["counts"].as_array().unwrap();
    assert_eq!(counts.len(), 256);
    for (index, count) in counts.iter().enumerate() {
        let expected = match index { 0 => 2, 5 | 255 => 1, _ => 0 };
        assert_eq!(*count, serde_json::json!(expected), "index {index}");
    }
    assert_eq!(serde_json::from_value::<CountVector256>(wire).unwrap(), v);
}

// Twin of Swift `countVectorDecodeRefusesWrongCountsLength`.
#[cfg(feature = "serde-support")]
#[test]
fn count_vector_decode_refuses_wrong_counts_length() {
    for length in [255, 257] {
        let wire = serde_json::json!({"counts": vec![0; length], "n": 0});
        assert!(serde_json::from_value::<CountVector256>(wire).is_err(), "length {length}");
    }
}

/// Twin of `mergeWithZeroIsIdentity` in CountVector256Tests.swift.
#[test]
fn merge_with_zero_is_identity() {
    let v = CountVector256::fold(&[with_bits(&[0, 5]), with_bits(&[0, 255])]);
    let mut merged = v.clone();
    merged.merge(&CountVector256::zero());
    assert_eq!(merged, v);
    assert_eq!(merged.n(), 2);
    assert_eq!(merged.counts()[0], 2);
    let mut zero = CountVector256::zero();
    zero.merge(&v);
    assert_eq!(zero, v);
    assert_eq!(v.clone() + CountVector256::zero(), v);
}

/// Twin of `majorityVoteDiffersFromOrReduce` in CountVector256Tests.swift.
#[test]
fn majority_vote_differs_from_or_reduce() {
    let members = [with_bits(&[0, 1]), with_bits(&[0, 2]), with_bits(&[0, 3])];
    assert_eq!(CountVector256::fold(&members).majority_vote(), Fingerprint256::new(0x1, 0, 0, 0));
    assert_eq!(crate::or_reduce::reduce(members), Fingerprint256::new(0xF, 0, 0, 0));
}

#[test]
fn accumulate_counts_set_bits() {
    let mut cv = CountVector256::zero();
    cv.accumulate(&with_bits(&[0, 64, 255]));
    assert_eq!(cv.n(), 1);
    assert_eq!(cv.counts()[0], 1);
    assert_eq!(cv.counts()[64], 1);
    assert_eq!(cv.counts()[255], 1);
    assert_eq!(cv.counts()[1], 0);
    assert_eq!(cv.counts().iter().sum::<u32>(), 3);
}

#[test]
fn empty_vector_is_identity() {
    let empty = CountVector256::zero();
    assert_eq!(empty.n(), 0);
    assert_eq!(empty.majority_vote(), Fingerprint256::ZERO);
    assert_eq!(empty.profile(), vec![0.0f32; 256]);
}

#[test]
fn tree_fold_equals_direct_accumulation() {
    let all = fingerprints(42, 300);
    let direct = CountVector256::fold(&all);
    let g1 = CountVector256::fold(&all[0..137]);
    let g2 = CountVector256::fold(&all[137..255]);
    let g3 = CountVector256::fold(&all[255..300]);
    let merged = g1 + g2 + g3;
    assert_eq!(merged, direct);
    assert_eq!(merged.n(), 300);
}

#[test]
fn merge_is_commutative_and_associative() {
    let a = CountVector256::fold(&fingerprints(1, 50));
    let b = CountVector256::fold(&fingerprints(2, 70));
    let c = CountVector256::fold(&fingerprints(3, 90));
    assert_eq!(a.clone() + b.clone(), b.clone() + a.clone());
    assert_eq!((a.clone() + b.clone()) + c.clone(), a.clone() + (b.clone() + c.clone()));
}

#[test]
fn majority_vote_strict_threshold() {
    // bit 0: 3 of 4 (majority -> set); bit 1: 2 of 4 (tie -> clear);
    // bit 2: 1 of 4 (minority -> clear).
    let members = vec![
        with_bits(&[0, 1, 2]),
        with_bits(&[0, 1]),
        with_bits(&[0]),
        with_bits(&[]),
    ];
    let cv = CountVector256::fold(&members);
    assert_eq!(cv.n(), 4);
    assert_eq!(cv.counts()[0], 3);
    assert_eq!(cv.counts()[1], 2);
    assert_eq!(cv.counts()[2], 1);
    let mv = cv.majority_vote();
    assert!(mv.bit(0), "strict majority sets the bit");
    assert!(!mv.bit(1), "exact tie does not set the bit");
    assert!(!mv.bit(2), "minority does not set the bit");
}

#[test]
fn profile_is_count_over_n() {
    let members = vec![
        with_bits(&[10]),
        with_bits(&[10]),
        with_bits(&[10]),
        with_bits(&[]),
        with_bits(&[]),
    ];
    let cv = CountVector256::fold(&members);
    let p = cv.profile();
    assert!((p[10] - 0.6).abs() < 1e-6);
    assert!((p[11] - 0.0).abs() < 1e-6);
}
