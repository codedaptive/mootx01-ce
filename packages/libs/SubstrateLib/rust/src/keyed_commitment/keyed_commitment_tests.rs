// codechi:test rit
use super::*;
use crate::merkle_hash;
use substrate_types::hlc::HLC;
use crate::merkle_hash::MerkleVectorInput;

fn test_uuid_bytes() -> [u8; 16] {
    [0x12, 0x34, 0x56, 0x78, 0x12, 0x34, 0x12, 0x34,
     0x12, 0x34, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc]
}

#[test]
fn commitment_deterministic() {
    let key = [0xAB; 32];
    let id = test_uuid_bytes();
    let c1 = commit(&key, 1, &id, b"hello", &[]);
    let c2 = commit(&key, 1, &id, b"hello", &[]);
    assert_eq!(c1.hmac_bytes, c2.hmac_bytes, "commitment must be deterministic");
    assert_eq!(c1.key_version, 1);
}

#[test]
fn domain_separation_commitment_vs_leaf() {
    let key = [0xAB; 32];
    let id = test_uuid_bytes();
    let commitment = commit(&key, 1, &id, b"data", &[]);
    let content_hash = merkle_hash::leaf(&id, b"data", &[]);
    assert_ne!(
        commitment.hmac_bytes.as_slice(),
        content_hash.bytes().as_slice(),
        "commitment and content hash must differ (domain separation + HMAC vs SHA256)"
    );
}

#[test]
fn different_key_different_commitment() {
    let id = test_uuid_bytes();
    let c1 = commit(&[0x01; 32], 1, &id, b"data", &[]);
    let c2 = commit(&[0x02; 32], 1, &id, b"data", &[]);
    assert_ne!(c1.hmac_bytes, c2.hmac_bytes, "different key = different commitment");
}

#[test]
fn key_version_preserved() {
    let id = test_uuid_bytes();
    let c = commit(&[0xAB; 32], 42, &id, b"data", &[]);
    assert_eq!(c.key_version, 42);
}

#[test]
fn commitment_with_vectors() {
    let key = [0xAB; 32];
    let id = test_uuid_bytes();
    let vecs = vec![
        MerkleVectorInput::new("model-a".into(), 0, vec![1.0, 2.0]),
    ];
    let c1 = commit(&key, 1, &id, b"content", &vecs);
    let c2 = commit(&key, 1, &id, b"content", &vecs);
    assert_eq!(c1, c2, "deterministic with vectors");

    let c3 = commit(&key, 1, &id, b"content", &[]);
    assert_ne!(c1, c3, "vectors change the commitment");
}

#[test]
fn audit_entry_round_trip() {
    let id = test_uuid_bytes();
    let commitment = commit(&[0xAB; 32], 1, &id, b"expunged data", &[]);
    let hlc = HLC::new(1_000_000, 1, 42);
    let entry = KeyedCommitmentAuditEntry::new(
        id, commitment.clone(), hlc, "GDPR request #12345".into(),
    );

    let mut log = CommitmentAuditLog::new();
    log.add(entry.clone());
    assert_eq!(log.count(), 1);

    let entries = log.entries_for_drawer(&id);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].drawer_id, id);
    assert_eq!(entries[0].commitment, commitment);
    assert_eq!(entries[0].tombstone_hlc, hlc);
    assert_eq!(entries[0].reason, "GDPR request #12345");
}

#[test]
fn audit_entry_idempotent_add() {
    let id = test_uuid_bytes();
    let commitment = commit(&[0xAB; 32], 1, &id, b"", &[]);
    let hlc = HLC::new(1_000_000, 1, 42);
    let entry = KeyedCommitmentAuditEntry::new(
        id, commitment, hlc, "test".into(),
    );

    let mut log = CommitmentAuditLog::new();
    log.add(entry.clone());
    log.add(entry);
    assert_eq!(log.count(), 1, "re-adding same entry is a no-op");
}

#[test]
fn audit_entry_merge_logs() {
    let id = test_uuid_bytes();
    let c1 = commit(&[0xAB; 32], 1, &id, b"a", &[]);
    let c2 = commit(&[0xAB; 32], 1, &id, b"b", &[]);
    let hlc1 = HLC::new(1_000_000, 1, 42);
    let hlc2 = HLC::new(2_000_000, 1, 42);

    let mut log1 = CommitmentAuditLog::new();
    log1.add(KeyedCommitmentAuditEntry::new(id, c1, hlc1, "first".into()));

    let mut log2 = CommitmentAuditLog::new();
    log2.add(KeyedCommitmentAuditEntry::new(id, c2, hlc2, "second".into()));

    log1.merge(&log2);
    assert_eq!(log1.count(), 2, "merged log has entries from both");
}

#[test]
fn audit_entry_deterministic_id() {
    let id = test_uuid_bytes();
    let commitment = commit(&[0xAB; 32], 1, &id, b"", &[]);
    let hlc = HLC::new(1_000_000, 1, 42);
    let e1 = KeyedCommitmentAuditEntry::new(id, commitment.clone(), hlc, "test".into());
    let e2 = KeyedCommitmentAuditEntry::new(id, commitment, hlc, "test".into());
    assert_eq!(e1.id, e2.id, "same fields = same deterministic ID");
    // Pinned vector: the content ID is a conformance contract, so any change to the encoding fails this test.
    let expected = "8a0cbc8846dcdbd7d60032f55278bbc3ef5aa5575c584d248036d46e08c0a7c6";
    let hex: String = e1.id.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(hex, expected, "cross-port conformance: content-ID must match Swift");
}

#[test]
fn audit_entry_ordered_entries() {
    let id = test_uuid_bytes();
    let c1 = commit(&[0xAB; 32], 1, &id, b"a", &[]);
    let c2 = commit(&[0xAB; 32], 1, &id, b"b", &[]);
    let hlc_early = HLC::new(1_000_000, 1, 42);
    let hlc_late = HLC::new(2_000_000, 1, 42);

    let mut log = CommitmentAuditLog::new();
    // Later HLC inserted first: the order must come from the HLC, not insertion order.
    log.add(KeyedCommitmentAuditEntry::new(id, c2, hlc_late, "late".into()));
    log.add(KeyedCommitmentAuditEntry::new(id, c1, hlc_early, "early".into()));

    let ordered = log.ordered_entries();
    assert_eq!(ordered[0].reason, "early");
    assert_eq!(ordered[1].reason, "late");
}

#[test]
fn hex_string() {
    assert_eq!(KeyedCommitmentValue::new([0xAB; 32], 1).hex_string(), "ab".repeat(32));
}

#[test]
fn audit_entry_merge_converges_in_either_order() {
    let id = test_uuid_bytes();
    let first = KeyedCommitmentAuditEntry::new(id, commit(&[0xAB; 32], 1, &id, b"a", &[]), HLC::new(1, 0, 1), "first".into());
    let second = KeyedCommitmentAuditEntry::new(id, commit(&[0xAB; 32], 1, &id, b"b", &[]), HLC::new(2, 0, 1), "second".into());
    let mut a = CommitmentAuditLog::new();
    let mut b = CommitmentAuditLog::new();
    a.add(first.clone());
    b.add(second.clone());
    let mut ab = CommitmentAuditLog::new();
    ab.merge(&a);
    ab.merge(&b);
    let mut ba = CommitmentAuditLog::new();
    ba.merge(&b);
    ba.merge(&a);
    assert_eq!(ab.count(), 2);
    assert_eq!(ba.count(), 2);
    assert_eq!(ab.ordered_entries(), ba.ordered_entries());
    assert_eq!(ab.ordered_entries().iter().map(|entry| entry.id).collect::<Vec<_>>(), vec![first.id, second.id]);
    ab.merge(&ba);
    assert_eq!(ab.count(), 2);
    assert_eq!(ab.ordered_entries(), ba.ordered_entries());
}
