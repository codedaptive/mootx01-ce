// codechi:test zit
//! Replication tests: blob copy in a full snapshot.

use super::support::{make_storage, synthetic_schema};
use crate::replication::flush;
use crate::storage::Storage;

// ── §9.B Blob copy — full snapshot ────────────────────────────────────

/// §9.B1 — Full snapshot with N blobs: all N arrive at destination byte-identical.
#[test]
fn full_snapshot_copies_all_blobs_byte_identical() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Write 4 blobs with distinct keys and payloads (including zero-length).
    let blob_payloads: Vec<(&str, Vec<u8>)> = vec![
        ("blob:alpha",   vec![0xDE, 0xAD, 0xBE, 0xEF]),
        ("blob:beta",    vec![0x01, 0x02, 0x03]),
        ("blob:gamma",   vec![0xFF; 64]),
        ("blob:delta",   vec![]),  // zero-length blob
    ];
    for (key, bytes) in &blob_payloads {
        source.blob_store().put(key, bytes).expect("put failed");
    }

    let cursor = flush(&source, &destination, &schema).expect("flush failed");
    assert_eq!(cursor.blobs_written, blob_payloads.len(),
        "Flush cursor must report {} blobs written", blob_payloads.len());

    // All blobs must be present at destination and byte-identical.
    for (key, expected_bytes) in &blob_payloads {
        let actual = destination
            .blob_store()
            .get(key)
            .expect("get failed")
            .unwrap_or_else(|| panic!("blob '{}' absent from destination", key));
        assert_eq!(&actual, expected_bytes,
            "Blob '{}' must be byte-identical at destination", key);
    }
}

/// §9.B2 — Idempotent second flush: no duplicate blobs created.
#[test]
fn full_snapshot_blob_copy_is_idempotent() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    source.blob_store().put("idempotent-blob", &[0xAA, 0xBB]).expect("put");

    // First flush.
    let c1 = flush(&source, &destination, &schema).expect("flush 1");
    assert_eq!(c1.blobs_written, 1);

    // Second flush — same blob key, same bytes.
    let c2 = flush(&source, &destination, &schema).expect("flush 2");
    assert_eq!(c2.blobs_written, 1); // still touches the 1 blob

    // Destination must have exactly 1 blob key.
    let keys = destination.blob_store().list_keys().expect("list_keys");
    assert_eq!(keys.len(), 1, "Second flush must not duplicate blobs");
}

/// §9.B3 — Full snapshot with zero blobs: blobs_written is 0, no error.
#[test]
fn full_snapshot_zero_blobs_produces_zero_count() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let cursor = flush(&source, &destination, &schema).expect("flush failed");
    assert_eq!(cursor.blobs_written, 0,
        "Empty source must produce blobs_written == 0");
}
