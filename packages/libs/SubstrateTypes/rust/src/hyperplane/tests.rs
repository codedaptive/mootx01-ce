// codechi:test zit
// Over 150 lines: hyperplane's whole test module, kept in one file so test IDs stay hyperplane::tests::<name>.

use super::*;

#[test]
fn diversified_seed_vectors() {
    let base = std::array::from_fn::<_, 32, _>(|i| i as u8);
    let expected: [[u8; 32]; 4] = [
        [0x8b, 0xe5, 0x41, 0x09, 0xe6, 0xc7, 0xdf, 0x96,
         0x65, 0x4d, 0xab, 0x72, 0x08, 0xde, 0x44, 0x1a,
         0xa6, 0xd2, 0xad, 0x1f, 0x20, 0xe8, 0xb9, 0xd8,
         0x39, 0xb5, 0xd0, 0xdf, 0x66, 0x27, 0x59, 0xfc],
        [0xf4, 0xf8, 0x04, 0x92, 0x7b, 0xf0, 0x5e, 0xce,
         0x1a, 0xe9, 0xbb, 0x03, 0xb2, 0x89, 0x21, 0x65,
         0xba, 0x11, 0x45, 0xb1, 0x32, 0x54, 0xfa, 0xc5,
         0xe0, 0x70, 0x86, 0x10, 0xfd, 0xd6, 0x0d, 0x79],
        [0xcb, 0xb8, 0x54, 0xf3, 0xb0, 0x8d, 0x8d, 0x17,
         0x32, 0x6b, 0x90, 0x8d, 0xbb, 0xc1, 0x09, 0xd2,
         0x56, 0xa2, 0x57, 0x72, 0xf3, 0x19, 0x8c, 0xf4,
         0x0c, 0xcd, 0xae, 0x15, 0x86, 0x27, 0xf6, 0xe7],
        [0x42, 0x4f, 0x90, 0x87, 0x4f, 0xe4, 0x67, 0xab,
         0x8f, 0xd9, 0x2f, 0xeb, 0x80, 0x7a, 0x06, 0x6b,
         0x69, 0x27, 0x75, 0x50, 0x52, 0x4d, 0xee, 0x08,
         0xdd, 0xab, 0xdc, 0x0a, 0x49, 0x51, 0xf8, 0xad],
    ];
    for (block, bytes) in expected.iter().enumerate() {
        assert_eq!(HyperplaneFamily::diversified_seed(&base, block), *bytes,
                   "block {block}");
    }
}

#[test]
fn canonical_hash_vector() {
    let planes = (0..64).map(|i| Hyperplane::new(vec![i], vec![0], 64)).collect();
    let family = HyperplaneFamily::new(1, 64, planes);
    assert_eq!(family.canonical_hash(), 0x117f1aa22ddf722c);
}

/// Twin of `hyperplaneWireShape` in HyperplaneTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_wire_shape() {
    let plane = Hyperplane::new(vec![5], vec![2], 3);
    let wire = serde_json::json!({"positiveMask": [5], "negativeMask": [2], "bitLength": 3});
    assert_eq!(serde_json::to_value(&plane).unwrap(), wire);
    assert_eq!(serde_json::from_value::<Hyperplane>(wire).unwrap(), plane);
}

/// Twin of `hyperplaneFamilyWireShape` in HyperplaneFamilyTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_family_wire_shape() {
    let family = HyperplaneFamily::block_families(&[0x42; 32], 1.0)[1].clone();
    let wire = serde_json::to_value(&family).unwrap();
    let object = wire.as_object().unwrap();
    assert_eq!(object.len(), 3);
    assert_eq!(object.get("blockIndex"), Some(&serde_json::json!(1)));
    assert_eq!(object.get("inputBitLength"), Some(&serde_json::json!(64)));
    assert_eq!(object.get("planes").unwrap().as_array().unwrap().len(), 64);
    assert_eq!(serde_json::from_value::<HyperplaneFamily>(wire).unwrap(), family);
}

#[cfg(feature = "serde-support")]
fn plane_json(bit_length: usize) -> serde_json::Value {
    serde_json::json!({"positiveMask": [5], "negativeMask": [2], "bitLength": bit_length})
}

#[cfg(feature = "serde-support")]
fn family_json() -> serde_json::Value {
    serde_json::json!({"blockIndex": 1, "inputBitLength": 64, "planes": vec![plane_json(64); 64]})
}

// Twin of Swift `hyperplaneDecodeRefusesUnequalMaskLengths`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_decode_refuses_unequal_mask_lengths() {
    let wire = serde_json::json!({"positiveMask": [5], "negativeMask": [], "bitLength": 64});
    let result = serde_json::from_value::<Hyperplane>(wire);
    assert!(result.is_err(), "unequal masks must be rejected");
    assert!(result.unwrap_err().to_string().contains("positiveMask and negativeMask must have equal length"));
}

// Twin of Swift `hyperplaneDecodeRefusesMasksShorterThanBitLength`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_decode_refuses_masks_shorter_than_bit_length() {
    let result = serde_json::from_value::<Hyperplane>(plane_json(65));
    assert!(result.is_err(), "short masks must be rejected");
    assert!(result.unwrap_err().to_string().contains("masks must cover bitLength"));
}

// Twin of Swift `hyperplaneDecodeAcceptsMasksCoveringBitLengthExactly`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_decode_accepts_masks_covering_bit_length_exactly() {
    let decoded = serde_json::from_value::<Hyperplane>(plane_json(64)).unwrap();
    assert_eq!(decoded, Hyperplane::new(vec![5], vec![2], 64));
}

// Twin of Swift `hyperplaneDecodeRefusesNegativeBitLength`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_decode_refuses_negative_bit_length() {
    let wire = serde_json::json!({"positiveMask": [5], "negativeMask": [2], "bitLength": -1});
    assert!(serde_json::from_value::<Hyperplane>(wire).is_err());
}

// Twin of Swift `hyperplaneFamilyDecodeRefusesBlockIndexOutOfRange`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_family_decode_refuses_block_index_out_of_range() {
    let mut wire = family_json();
    wire["blockIndex"] = serde_json::json!(-1);
    assert!(serde_json::from_value::<HyperplaneFamily>(wire.clone()).is_err());
    wire["blockIndex"] = serde_json::json!(4);
    let result = serde_json::from_value::<HyperplaneFamily>(wire);
    assert!(result.is_err(), "block index 4 must be rejected");
    assert!(result.unwrap_err().to_string().contains("blockIndex must be 0...3"));
}

// Twin of Swift `hyperplaneFamilyDecodeRefusesWrongPlaneCount`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_family_decode_refuses_wrong_plane_count() {
    for count in [63, 65] {
        let mut wire = family_json();
        wire["planes"] = serde_json::json!(vec![plane_json(64); count]);
        let result = serde_json::from_value::<HyperplaneFamily>(wire);
        assert!(result.is_err(), "plane count {count} must be rejected");
        assert!(result.unwrap_err().to_string().contains("family requires exactly 64 planes"));
    }
}

// Twin of Swift `hyperplaneFamilyDecodeRefusesPlaneWidthMismatch`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_family_decode_refuses_plane_width_mismatch() {
    let mut wire = family_json();
    wire["planes"][63] = plane_json(63);
    let result = serde_json::from_value::<HyperplaneFamily>(wire);
    assert!(result.is_err(), "mismatched plane width must be rejected");
    assert!(result.unwrap_err().to_string().contains("every plane's bitLength must equal inputBitLength"));
}

// Twin of Swift `hyperplaneFamilyDecodeRefusesNegativeInputBitLength`.
#[cfg(feature = "serde-support")]
#[test]
fn hyperplane_family_decode_refuses_negative_input_bit_length() {
    let mut wire = family_json();
    wire["inputBitLength"] = serde_json::json!(-1);
    assert!(serde_json::from_value::<HyperplaneFamily>(wire).is_err());
}

/// Twin of `blockFamiliesAreIndependent` in HyperplaneFamily+BlockFamiliesTests.swift.
#[test]
fn block_families_are_independent() {
    use std::collections::HashSet;

    let fams = HyperplaneFamily::block_families(&[0x42; 32], 1.0);
    assert_eq!(fams.iter().map(|family| family.input_bit_length).collect::<Vec<_>>(), [192, 64, 64, 64]);
    assert_eq!(fams.iter().map(|family| family.block_index).collect::<Vec<_>>(), [0, 1, 2, 3]);
    for (family, width) in fams.iter().zip([192, 64, 64, 64]) {
        assert_eq!(family.planes.len(), 64);
        assert!(family.planes.iter().all(|plane| plane.bit_length == width));
    }
    assert_eq!(fams.iter().map(HyperplaneFamily::canonical_hash).collect::<HashSet<_>>().len(), 4);
}

#[test]
fn deterministic_generation() {
    let seed = [0xABu8; 32];
    let f1 = HyperplaneFamily::generate(&seed, 0, 192, 1.0);
    let f2 = HyperplaneFamily::generate(&seed, 0, 192, 1.0);
    assert_eq!(f1, f2);
}

#[test]
fn different_seeds_differ() {
    let seed_a = [0xABu8; 32];
    let seed_b = [0xCDu8; 32];
    let fa = HyperplaneFamily::generate(&seed_a, 0, 64, 1.0);
    let fb = HyperplaneFamily::generate(&seed_b, 0, 64, 1.0);
    assert_ne!(fa, fb);
}

#[test]
fn sign_positive_when_majority_aligned() {
    // hand-craft a hyperplane: +1 at bits 0,1,2,3; -1 at bit 4
    let pos = vec![0b0000_1111u64];
    let neg = vec![0b0001_0000u64];
    let h = Hyperplane::new(pos, neg, 5);
    // input with bits 0,1,2,3 set and bit 4 unset → 4 pos, 0 neg
    assert!(h.sign(&[0b0000_1111u64]));
    // input with bit 4 set and bits 0..3 unset → 0 pos, 1 neg
    assert!(!h.sign(&[0b0001_0000u64]));
}

// Characterization: pins the canonical hash of a generated family so any
// change to SplitMix64 seeding, draw order or mask layout fails here.
#[test]
fn generate_pinned_hash_for_repeated_seed() {
    let f = HyperplaneFamily::generate(&[0xABu8; 32], 0, 192, 1.0);
    assert_eq!(f.canonical_hash(), 0x45c85376f4d966ef);
}

// Characterization: a seed with distinct bytes defends the little-endian
// byte order that SplitMix64::new reads each 8-byte word with.
#[test]
fn generate_pinned_hash_for_sequential_seed() {
    let seed: [u8; 32] = std::array::from_fn(|i| i as u8);
    let f = HyperplaneFamily::generate(&seed, 0, 192, 1.0);
    assert_eq!(f.canonical_hash(), 0xbc8f018d4cdb2e9f);
}
