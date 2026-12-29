// codechi:test zit
use convergence_kit::{envelope_signing_bytes, verify_signature, LocalIdentity, PackedHLC, PayloadKind};

// MARK: - Canonical signing bytes conformance

/// Verify that `envelope_signing_bytes` is deterministic: same inputs,
/// same output on every call.
#[test]
fn envelope_signing_bytes_are_deterministic() {
    let pk = [0xAB_u8; 32];
    let payload = b"test-payload-data";
    let hlc = PackedHLC { physical_time: 1_000_000, logical_count: 7, node_id: 3 };
    let a = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload, &hlc);
    let b = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload, &hlc);
    assert_eq!(a, b);
}

/// Verify that different inputs produce different canonical bytes.
#[test]
fn envelope_signing_bytes_differ_on_different_inputs() {
    let pk = [0xAB_u8; 32];
    let payload_a = b"payload-A";
    let payload_b = b"payload-B";
    let hlc = PackedHLC { physical_time: 100, logical_count: 1, node_id: 1 };
    let bytes_a = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload_a, &hlc);
    let bytes_b = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload_b, &hlc);
    assert_ne!(bytes_a, bytes_b);
}

/// Golden-vector test for `envelope_signing_bytes`.
///
/// This vector is the cross-port conformance anchor. The Swift
/// `envelopeSigningBytes(...)` must produce the same 57 bytes for these
/// inputs (32 + 1 + 4 + 4 + 8 + 4 + 4 = 57, for a 4-byte payload "ABCD").
///
/// Layout:
///   [0..31]  sender_public_key: 0x01 × 32
///   [32]     payload_kind: 0x01 (SyncRecordBatch)
///   [33..36] payload_len LE u32: 4 → 04 00 00 00
///   [37..40] payload: 0x41 0x42 0x43 0x44 ("ABCD")
///   [41..48] physical_time LE i64: 1234567890 → D2 02 96 49 00 00 00 00
///   [49..52] logical_count LE i32: 5 → 05 00 00 00
///   [53..56] node_id LE i32: 2 → 02 00 00 00
#[test]
fn envelope_signing_bytes_golden_vector() {
    let pk = [0x01_u8; 32];
    let payload = b"ABCD";
    let hlc = PackedHLC { physical_time: 1_234_567_890_i64, logical_count: 5_i32, node_id: 2_i32 };
    let got = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload, &hlc);

    // Build the expected bytes manually to make the layout explicit.
    let mut expected = Vec::with_capacity(57);
    expected.extend_from_slice(&[0x01_u8; 32]);        // public key
    expected.push(0x01);                               // SyncRecordBatch
    expected.extend_from_slice(&4_u32.to_le_bytes()); // payload_len
    expected.extend_from_slice(b"ABCD");               // payload
    expected.extend_from_slice(&1_234_567_890_i64.to_le_bytes()); // physical_time
    expected.extend_from_slice(&5_i32.to_le_bytes());  // logical_count
    expected.extend_from_slice(&2_i32.to_le_bytes());  // node_id

    assert_eq!(got, expected,
        "canonical signing bytes do not match golden vector — cross-port parity broken");
}

/// Sign an envelope on one side and verify using `verify_signature`
/// over the canonical bytes — end-to-end signing conformance test.
#[test]
fn envelope_sign_and_verify_roundtrip() {
    let id = LocalIdentity::generate();
    let pk = id.public_key_bytes();
    let payload = b"sync-batch-payload";
    let hlc = PackedHLC { physical_time: 9_000_000, logical_count: 1, node_id: 0 };

    let signing_bytes = envelope_signing_bytes(&pk, PayloadKind::SyncRecordBatch, payload, &hlc);
    let signature = id.sign(&signing_bytes);

    // Verify with the public key: must succeed.
    assert!(verify_signature(&signature, &signing_bytes, &pk),
        "self-sign/verify roundtrip failed");

    // Verify with tampered bytes: must fail.
    let mut tampered = signing_bytes.clone();
    tampered[0] ^= 0xFF;
    assert!(!verify_signature(&signature, &tampered, &pk),
        "tampered bytes should not verify");

    // Verify with wrong public key: must fail.
    let other_id = LocalIdentity::generate();
    assert!(!verify_signature(&signature, &signing_bytes, &other_id.public_key_bytes()),
        "wrong key should not verify");
}
