// codechi:test zit
//! SHA-256 conformance for SubstrateKernel: the audit content-ID preimage and the
//! RFC 6234 test vectors.
//!
//! The audit content-ID preimage (95 bytes, built field by field from
//! SubstrateLib `AuditGate.contentID`) and its SHA-256 digest. The SubstrateLib
//! test pins the first 16 digest bytes as content ID `eba1f4509f84abe2a472d99fb621334b`.
//! This file does not depend on SubstrateLib; the bytes are fixed here.
//!
//! RFC 6234 SHA-256 vectors. Byte-aligned cases 1, 2, 3, 4, 6, 8, and 10 run
//! through the byte API with the RFC's repeat counts, plus the RFC `randomtest`
//! chain seeded with SHA256_SEED.
//!
//! API fact stated for the reader: `sha256::hash` takes whole bytes only. RFC 6234
//! cases 5, 7, and 9 end in a partial byte (FinalBits: 5, 3, and 3 trailing bits).
//! The byte API cannot express those bits, so those cases are absent here.
//!
//! The RFC case digests are from the RFC 6234 `hashes[]` table.

use substrate_kernel::sha256;

/// Decodes a hex string (case-insensitive, even length) into bytes. The test
/// suite has no hex crate, so this is a hand-written decoder.
fn hex_to_bytes(hex: &str) -> Vec<u8> {
    assert!(hex.len() % 2 == 0, "hex literal has odd length: {}", hex.len());
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let s = std::str::from_utf8(pair).expect("hex literal is ASCII");
            u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("bad hex pair {s:?}: {e}"))
        })
        .collect()
}

/// Upper-case hex, matching the RFC 6234 table's rendering.
fn hex_upper(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn assert_sha256(label: &str, message: &[u8], expected_upper_hex: &str) {
    let digest = sha256::hash(message);
    assert_eq!(hex_upper(&digest), expected_upper_hex, "{label}: SHA-256 digest mismatch");
}

// ---------------------------------------------------------------------------
// Bridge to SubstrateTypes (SUBSTRATETYPES_SPEC section 5.8 and 5.9)
// ---------------------------------------------------------------------------

// SubstrateTypes computes no SHA-256 (I-30 layering), so `ContentHash::TOMBSTONE` and
// `MerkleRoot::EMPTY` are stored there as byte literals. These tests pin SubstrateKernel's
// SHA-256 output for the one-byte domain tags; SubstrateTypes pins its own literals.

/// Pins SHA-256 output for the TOMBSTONE tag byte 0x02.
#[test]
fn tombstone_tag_byte_digest() {
    assert_sha256(
        "TOMBSTONE tag 0x02",
        &[0x02],
        "DBC1B4C900FFE48D575B5DA5C638040125F65DB0FE3E24494B76EA986457D986",
    );
}

/// Pins SHA-256 output for the INTERIOR tag byte 0x01.
#[test]
fn interior_tag_byte_digest() {
    assert_sha256(
        "INTERIOR tag 0x01",
        &[0x01],
        "4BF5122F344554C53BDE2EBB8CD2B7E3D1600AD631C385A5D7CCE23C7785459A",
    );
}

// ---------------------------------------------------------------------------
// Audit content-ID preimage
// ---------------------------------------------------------------------------

/// The 95-byte preimage as hex, one literal per field. The comments name each
/// field and its source (SubstrateLib AuditGate.contentID, audit_gate.rs content_id).
const AUDIT_CONTENT_ID_PREIMAGE_HEX: &str = concat!(
    // estate uuid(1): 16 bytes, UUID byte order (15 zero bytes, then 0x01)
    "00000000000000000000000000000001",
    // row uuid(2): 16 bytes (15 zero bytes, then 0x02)
    "00000000000000000000000000000002",
    // hlc.wireBytes for HLC(physicalTime: 7, logicalCount: 0, nodeID: 0):
    // physical i64 little-endian (8 bytes), logical u32 little-endian (4), node u32 little-endian (4)
    "07000000000000000000000000000000",
    // verb utf8 "mutate" followed by a 0x00 terminator (7 bytes)
    "6d757461746500",
    // after bitmaps: three Int64 values as u64 big-endian: 0, 2, 0 (24 bytes)
    "0000000000000000",
    "0000000000000002",
    "0000000000000000",
    // anchor LatticeAnchor(udcCode: 1, qidPointer: 0) as u64 big-endian (16 bytes)
    "0000000000000001",
    "0000000000000000",
);

/// Builds the same 95 bytes from typed fields, following the field order of
/// AuditGate.contentID. The test compares this with the hex literal, so a
/// mismatch between the literal and the field layout fails the test.
fn audit_content_id_preimage_from_fields() -> Vec<u8> {
    let mut out = Vec::with_capacity(95);
    out.extend_from_slice(&1u128.to_be_bytes()); // estate uuid(1)
    out.extend_from_slice(&2u128.to_be_bytes()); // row uuid(2)
    out.extend_from_slice(&7i64.to_le_bytes()); // hlc physical
    out.extend_from_slice(&0u32.to_le_bytes()); // hlc logical
    out.extend_from_slice(&0u32.to_le_bytes()); // hlc node
    out.extend_from_slice(b"mutate");
    out.push(0x00);
    for bitmap in [0u64, 2, 0] {
        out.extend_from_slice(&bitmap.to_be_bytes());
    }
    for pointer in [1u64, 0] {
        out.extend_from_slice(&pointer.to_be_bytes());
    }
    out
}

#[test]
fn audit_content_id_preimage_hex_literal_matches_field_layout() {
    let from_hex = hex_to_bytes(AUDIT_CONTENT_ID_PREIMAGE_HEX);
    assert_eq!(from_hex.len(), 95, "audit content-ID preimage must be 95 bytes");
    assert_eq!(
        from_hex,
        audit_content_id_preimage_from_fields(),
        "hex literal must equal the field-by-field AuditGate.contentID layout"
    );
}

#[test]
fn audit_content_id_preimage_digest() {
    let preimage = hex_to_bytes(AUDIT_CONTENT_ID_PREIMAGE_HEX);
    // Full digest: the first 16 bytes are the content ID that the SubstrateLib
    // test pins as eba1f4509f84abe2a472d99fb621334b.
    assert_sha256(
        "audit content-ID preimage",
        &preimage,
        "EBA1F4509F84ABE2A472D99FB621334BDD7240B1B3468C5CCD53D8B3B6018A2C",
    );
}

// ---------------------------------------------------------------------------
// RFC 6234 SHA-256, byte-aligned cases
// ---------------------------------------------------------------------------

/// RFC 6234 case 8 input (TEST8_256): 16 bytes.
const TEST8_256_HEX: &str = "e3d72570dcdd787ce3887ab2cd684652";

/// RFC 6234 case 10 input (TEST10_256): 163 bytes, transcribed from the RFC's
/// C string literals. The RFC escapes are reproduced byte for byte as hex.
const TEST10_256_HEX: &str = concat!(
    "8326754e2277372f4fc12b20527afef04d8a056971b11ad57123a7c137760000",
    "d7bef6f3c1f7a9083aa39d810db310777dab8b1e7f02b84a26c773325f8b2374",
    "de7a4b5a58cb5c5cf35bcee6fb946e5bd694fa593a8beb3f9d6592ecedaa66ca",
    "82a29d0c51bcf9336230e5d784e4c0a43f8d79a30a165cbabe452b774b9c7109",
    "a97d138f129228966f6c0adc106aad5a9fdd30825769b2c671af6759df28eb39",
    "3d54d6",
);

/// RFC 6234 case 1 (TEST1): the three-byte message "abc", repeated once.
#[test]
fn rfc6234_sha256_case1_abc() {
    assert_sha256(
        "RFC 6234 SHA-256 case 1",
        b"abc",
        "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
    );
}

/// RFC 6234 case 2 (TEST2_1): a 56-byte message that spans two padded blocks, repeated once.
#[test]
fn rfc6234_sha256_case2_56_byte_message() {
    let message = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    assert_eq!(message.len(), 56, "TEST2_1 is 56 bytes");
    assert_sha256(
        "RFC 6234 SHA-256 case 2",
        message,
        "248D6A61D20638B8E5C026930C3E6039A33CE45964FF2167F6ECEDD419DB06C1",
    );
}

/// RFC 6234 case 3 (TEST3): one million 'a' bytes, repeated once (TEST3 is "a" times 1000000).
#[test]
fn rfc6234_sha256_case3_one_million_a() {
    let message = vec![b'a'; 1_000_000];
    assert_sha256(
        "RFC 6234 SHA-256 case 3",
        &message,
        "CDC76E5C9914FB9281A1C7E284D73E67F1809A48A497200E046D39CCC7112CD0",
    );
}

/// RFC 6234 case 4 (TEST4): TEST4a and TEST4b are each "01234567" x 4, so TEST4
/// is "01234567" x 8 (64 bytes), an exact multiple of 512 bits. The RFC repeats
/// it 10 times, giving 640 bytes.
#[test]
fn rfc6234_sha256_case4_640_bytes_repeated() {
    let message = b"01234567".repeat(80);
    assert_eq!(message.len(), 640, "TEST4 repeated 10 times is 640 bytes");
    assert_sha256(
        "RFC 6234 SHA-256 case 4",
        &message,
        "594847328451BDFA85056225462CC1D867D877FB388DF0CE35F25AB5562BFBB5",
    );
}

/// RFC 6234 case 6: the single byte 0x19, repeated once.
#[test]
fn rfc6234_sha256_case6_single_byte_0x19() {
    assert_sha256(
        "RFC 6234 SHA-256 case 6",
        &[0x19],
        "68AA2E2EE5DFF96E3355E6C7EE373E3D6A4E17F75F9518D843709C0C9BC3E3D4",
    );
}

/// RFC 6234 case 8 (TEST8_256): 16 bytes, repeated once.
#[test]
fn rfc6234_sha256_case8_16_bytes() {
    let message = hex_to_bytes(TEST8_256_HEX);
    assert_eq!(message.len(), 16, "TEST8_256 is 16 bytes");
    assert_sha256(
        "RFC 6234 SHA-256 case 8",
        &message,
        "175EE69B02BA9B58E2B0A5FD13819CEA573F3940A94F825128CF4209BEABB4E8",
    );
}

/// RFC 6234 case 10 (TEST10_256): 163 bytes, repeated once.
#[test]
fn rfc6234_sha256_case10_163_bytes() {
    let message = hex_to_bytes(TEST10_256_HEX);
    assert_eq!(message.len(), 163, "TEST10_256 is 163 bytes");
    assert_sha256(
        "RFC 6234 SHA-256 case 10",
        &message,
        "97DBCA7DF46D62C8A422C941DD7E835B8AD3361763F7E9B2D95F4F0DA6E1CCBC",
    );
}

// ---------------------------------------------------------------------------
// RFC 6234 SHA-256 randomtest
// ---------------------------------------------------------------------------

/// RFC 6234 SHA256_SEED: 32 bytes.
const SHA256_SEED_HEX: &str = "f41ece2613e4573915696b5adcd51ca328be3bf566a9ca99c9ceb0279c1cb0a7";

/// RFC 6234 SHA-256 randomresults, in round order (RANDOMCOUNT is 4).
const RFC_RANDOM_RESULTS: [&str; 4] = [
    "83D28614D49C3ADC1D6FC05DB5F48037C056F8D2A4CE44EC6457DEA5DD797CD1",
    "99DBE3127EF2E93DD9322D6A07909EB33B63995E529B3F954B8581621BB74D39",
    "8D4BE295BB64661CA3C7EFD129A2F725B33072DBDDE32385B9A87B9AF88EA76F",
    "40AF5D3F9716B040DF9408E31536B70FF906EC51B00447CA97D7DD97C12411F4",
];

/// Mirrors shatest.c `randomtest()`. Each round sets MD0 = MD1 = MD2 = seed, then
/// MDi = SHA-256(MDi-3 || MDi-2 || MDi-1) for i in 3..1003. The round's result,
/// and the seed for the next round, is MD1002. Each round therefore performs 1000
/// hashes, and every hash input is 96 bytes.
fn rfc_randomtest_chain(seed: [u8; 32], rounds: usize) -> Vec<[u8; 32]> {
    let mut seed = seed;
    let mut results = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let mut md: Vec<[u8; 32]> = vec![seed, seed, seed];
        for i in 3..1003 {
            let mut input = Vec::with_capacity(96);
            input.extend_from_slice(&md[i - 3]);
            input.extend_from_slice(&md[i - 2]);
            input.extend_from_slice(&md[i - 1]);
            md.push(sha256::hash(&input));
        }
        seed = md[1002];
        results.push(seed);
    }
    results
}

#[test]
fn rfc6234_sha256_randomtest_four_chained_results() {
    let seed_bytes = hex_to_bytes(SHA256_SEED_HEX);
    let seed: [u8; 32] = seed_bytes.try_into().expect("SHA256_SEED is 32 bytes");
    let results = rfc_randomtest_chain(seed, RFC_RANDOM_RESULTS.len());
    for (round, (got, want)) in results.iter().zip(RFC_RANDOM_RESULTS.iter()).enumerate() {
        assert_eq!(
            hex_upper(got),
            *want,
            "RFC 6234 SHA-256 randomtest round {round}"
        );
    }
}
