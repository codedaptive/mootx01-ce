// codechi:test rit
use super::*;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_root::MerkleRoot;

/// The test UUID bytes (12345678-1234-1234-1234-123456789abc) in
/// RFC 4122 big-endian form.
fn test_uuid_bytes() -> [u8; 16] {
    [0x12, 0x34, 0x56, 0x78, 0x12, 0x34, 0x12, 0x34,
     0x12, 0x34, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc]
}

#[test]
fn leaf_empty_content_no_vectors() {
    let id = test_uuid_bytes();
    let hash = leaf(&id, b"", &[]);
    let hash2 = leaf(&id, b"", &[]);
    assert_eq!(hash, hash2, "deterministic");
    let ts = tombstone(&id);
    assert_ne!(hash, ts, "leaf and tombstone must differ (domain separation)");
}

#[test]
fn leaf_with_content() {
    let id = test_uuid_bytes();
    let hash1 = leaf(&id, b"hello world", &[]);
    let hash2 = leaf(&id, b"hello world", &[]);
    assert_eq!(hash1, hash2, "deterministic");

    let hash3 = leaf(&id, b"different", &[]);
    assert_ne!(hash1, hash3, "different content = different hash");
}

#[test]
fn leaf_with_vectors() {
    let id = test_uuid_bytes();
    let vecs = vec![
        MerkleVectorInput::new("model-a".into(), 0, vec![1.0, 2.0, 3.0]),
        MerkleVectorInput::new("model-a".into(), 1, vec![4.0, 5.0, 6.0]),
    ];
    let hash = leaf(&id, b"content", &vecs);
    let hash2 = leaf(&id, b"content", &vecs);
    assert_eq!(hash, hash2, "deterministic with vectors");
}

#[test]
fn leaf_vector_sort_order_independent() {
    let id = test_uuid_bytes();
    let v1 = vec![
        MerkleVectorInput::new("model-b".into(), 0, vec![1.0]),
        MerkleVectorInput::new("model-a".into(), 0, vec![2.0]),
    ];
    let v2 = vec![
        MerkleVectorInput::new("model-a".into(), 0, vec![2.0]),
        MerkleVectorInput::new("model-b".into(), 0, vec![1.0]),
    ];
    assert_eq!(
        leaf(&id, b"x", &v1),
        leaf(&id, b"x", &v2),
        "vector sort order must not affect hash"
    );
}

#[test]
fn interior_empty_returns_empty_constant() {
    let root = interior(&[]);
    assert_eq!(root, MerkleRoot::EMPTY);
}

#[test]
fn interior_deterministic() {
    let id1 = [0xaa; 16];
    let id2 = [0xbb; 16];
    let h1 = ContentHash::new([0x11; 32]);
    let h2 = ContentHash::new([0x22; 32]);

    let root1 = interior(&[(id1, h1), (id2, h2)]);
    let root2 = interior(&[(id2, h2), (id1, h1)]);
    assert_eq!(root1, root2, "interior hash must be order-independent");
}

#[test]
fn tombstone_deterministic() {
    let id = test_uuid_bytes();
    let ts1 = tombstone(&id);
    let ts2 = tombstone(&id);
    assert_eq!(ts1, ts2, "tombstone must be deterministic");

    let other = [0x99; 16];
    let ts3 = tombstone(&other);
    assert_ne!(ts1, ts3, "different drawer id = different tombstone hash");
}

#[test]
fn interior_roots_empty_returns_empty_constant() {
    let root = interior_roots(&[]);
    assert_eq!(root, MerkleRoot::EMPTY);
}

#[test]
fn interior_roots_deterministic() {
    let id1 = [0xaa; 16];
    let id2 = [0xbb; 16];
    let r1 = MerkleRoot::new([0x11; 32]);
    let r2 = MerkleRoot::new([0x22; 32]);

    let root1 = interior_roots(&[(id1, r1), (id2, r2)]);
    let root2 = interior_roots(&[(id2, r2), (id1, r1)]);
    assert_eq!(root1, root2, "interior_roots hash must be order-independent");
}

#[test]
fn interior_and_interior_roots_produce_same_hash_for_same_bytes() {
    let id1 = [0xaa; 16];
    let id2 = [0xbb; 16];
    let bytes1 = [0x11; 32];
    let bytes2 = [0x22; 32];

    let from_content = interior(&[(id1, ContentHash::new(bytes1)), (id2, ContentHash::new(bytes2))]);
    let from_roots = interior_roots(&[(id1, MerkleRoot::new(bytes1)), (id2, MerkleRoot::new(bytes2))]);
    assert_eq!(
        from_content.bytes(), from_roots.bytes(),
        "same raw bytes must produce the same hash regardless of type wrapper"
    );
}


// Vector-substitution regression tests exercise the canonical leaf encoding.
// "v2" in the test names, messages and printed tag below names the encoding
// that writes each vector's identity (model_id + vector_index) into the
// preimage ahead of its floats. The tests check that different identities
// change the sample hashes; distinct preimages do not guarantee distinct
// hash outputs. The vectors also pin the cross-port encoding.
//

#[test]
fn v2_binding_model_id_changes_hash() {
    // Same floats, different model_id — must produce different hash.
    let id = test_uuid_bytes();
    let h1 = leaf(
        &id,
        b"test",
        &[MerkleVectorInput::new("model-a".into(), 0, vec![1.0, 2.0, 3.0])],
    );
    let h2 = leaf(
        &id,
        b"test",
        &[MerkleVectorInput::new("model-b".into(), 0, vec![1.0, 2.0, 3.0])],
    );
    assert_ne!(
        h1, h2,
        "v2 identity binding: same floats with different model_id must change the hash"
    );
}

#[test]
fn v2_binding_vector_index_changes_hash() {
    // Same floats, same model_id, different vector_index — must produce different hash.
    let id = test_uuid_bytes();
    let h1 = leaf(
        &id,
        b"test",
        &[MerkleVectorInput::new("model-a".into(), 0, vec![1.0, 2.0, 3.0])],
    );
    let h2 = leaf(
        &id,
        b"test",
        &[MerkleVectorInput::new("model-a".into(), 1, vec![1.0, 2.0, 3.0])],
    );
    assert_ne!(
        h1, h2,
        "v2 identity binding: same floats with different vector_index must change the hash"
    );
}

#[test]
fn v2_cross_port_conformance_vector() {
    // Pinned SHA-256 of the canonical leaf encoding for a fixed seed:
    // drawer 12345678-1234-1234-1234-123456789abc, content "hello", one
    // vector model-a/idx=0/[1.0, 2.0]. Any change to the encoding changes
    // this value.
    //
    // Derivation:
    //   domain tag: 0x00
    //   drawer id: 12 34 56 78 12 34 12 34 12 34 12 34 56 78 9a bc
    //   content len: 00 00 00 00 00 00 00 05
    //   content: 68 65 6c 6c 6f
    //   vector count: 00 00 00 01
    //   model_id len: 00 00 00 07
    //   model_id: 6d 6f 64 65 6c 2d 61
    //   vector_index: 00 00 00 00
    //   float count: 00 00 00 02
    //   float[0] 1.0f: 00 00 80 3f (LE)
    //   float[1] 2.0f: 00 00 00 40 (LE)
    let id = test_uuid_bytes();
    let expected_hex = "cb18e8a5dcff4eb955f731bf75c078b9390a175ff225cc67a1ff0f1d3fa192dc";
    let hash = leaf(
        &id,
        b"hello",
        &[MerkleVectorInput::new("model-a".into(), 0, vec![1.0_f32, 2.0_f32])],
    );
    let hex: String = hash.bytes().iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        hex, expected_hex,
        "v2 cross-port conformance vector mismatch — Swift and Rust must agree byte-for-byte"
    );
    // Print visible with `make test-one DIR=packages/libs/SubstrateLib/rust CARGO_TEST_ARGS="v2_cross_port_conformance_vector -- --nocapture"`.
    println!("v2-conformance-leaf-hex: {}", hex);
}

#[test]
fn non_nfc_model_id_byte_order_vector() {
    // Vectors sort by model_id in UTF-8 byte order, then vector_index.
    // Not Unicode-canonical order and not NFC order. "e\u{301}" (decomposed,
    // bytes 65 cc 81, vector_index 1) sorts before "\u{e9}" (precomposed,
    // bytes c3 a9, vector_index 0) because 0x65 < 0xc3, even though the
    // precomposed id is listed first in the input below.
    //
    // Model ids are not NFC-normalised before hashing (S-52): the two
    // spellings are distinct model identities and hash to different leaves.
    //
    // Preimage in sorted order (hex):
    //   0012345678123412341234123456789abc   domain 0x00 + drawer id
    //   0000000000000005 68656c6c6f          content "hello"
    //   00000002                             vector count
    //   00000003 65cc81 00000001 00000001 00000040
    //                                        "e\u{301}", idx 1, floats [2.0]
    //   00000002 c3a9 00000000 00000001 0000803f
    //                                        "\u{e9}", idx 0, floats [1.0]
    //
    // Swift twin: nonNFCModelIDByteOrderVector in
    // Tests/SubstrateLibTests/MerkleHashTests.swift.
    let id = test_uuid_bytes();
    let precomposed: String = "\u{e9}".into();
    let decomposed: String = "e\u{301}".into();
    assert_eq!(precomposed.as_bytes(), &[0xc3_u8, 0xa9_u8][..]);
    assert_eq!(decomposed.as_bytes(), &[0x65_u8, 0xcc_u8, 0x81_u8][..]);
    assert_ne!(precomposed, decomposed, "non-NFC spellings are distinct model ids");

    let vecs = vec![
        MerkleVectorInput::new("\u{e9}".into(), 0, vec![1.0_f32]),
        MerkleVectorInput::new("e\u{301}".into(), 1, vec![2.0_f32]),
    ];
    let hash = leaf(&id, b"hello", &vecs);
    let hex: String = hash.bytes().iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        hex,
        "b11ca69f9e163f47a78915b9ab26bbf9abdba749b7fb264dcfe3fd91877d6ac1",
        "non-NFC model_id byte-order vector mismatch — Swift and Rust must agree byte-for-byte"
    );

    // Input order must not change the hash: the same vectors reversed
    // sort to the same canonical preimage.
    let reversed = vec![vecs[1].clone(), vecs[0].clone()];
    assert_eq!(
        leaf(&id, b"hello", &reversed),
        hash,
        "vector input order must not affect the leaf hash"
    );
}

#[test]
fn vectors_change_hash() {
    let id = test_uuid_bytes();
    assert_ne!(leaf(&id, b"data", &[]),
        leaf(&id, b"data", &[MerkleVectorInput::new("m".into(), 0, vec![1.0])]));
}

#[test]
fn single_child() {
    assert_ne!(interior(&[(test_uuid_bytes(), ContentHash::new([0xAB; 32]))]), MerkleRoot::EMPTY);
}

#[test]
fn all_three_distinct() {
    let id = test_uuid_bytes();
    let leaf_hash = leaf(&id, b"", &[]);
    let tombstone_hash = tombstone(&id);
    let interior_hash = interior(&[(id, leaf_hash)]);
    assert_ne!(leaf_hash, tombstone_hash);
    assert_ne!(leaf_hash.bytes(), interior_hash.bytes());
    assert_ne!(tombstone_hash.bytes(), interior_hash.bytes());
}
