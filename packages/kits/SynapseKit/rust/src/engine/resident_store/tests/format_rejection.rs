// codechi:test zit
//! Sidecars that are refused: bad magic, earlier versions and a bad partition index.

use super::*;

// ── Bad magic ─────────────────────────────────────────────────────────

#[test]
fn bad_magic_returns_decoding_failure() {
    let mut bad = VEC_MAGIC.to_vec();
    bad[0] = 0x00; // corrupt
    bad.extend_from_slice(&VEC_VERSION.to_le_bytes());
    bad.push(0); // kind = binary
    bad.extend_from_slice(&32u32.to_le_bytes()); // stride
    bad.extend_from_slice(&0u32.to_le_bytes());  // count
    bad.extend_from_slice(&0u32.to_le_bytes());  // live_count
    bad.extend_from_slice(&0u32.to_le_bytes());  // generation_count
    bad.extend_from_slice(&0u32.to_le_bytes());  // tombstone_words=0
    let res = ResidentArrayStore::parse_sidecar(&bad);
    assert!(matches!(res, Err(SynapseKitError::DecodingFailure(_))));
}

// ── Earlier format versions are rejected ─────────────────────────────

/// A 0x0002 sidecar (no generation stamp) fails to parse, so `load`
/// starts empty and the store rebuilds it once under the new format.
#[test]
fn previous_format_version_is_rejected() {
    let mut old = VEC_MAGIC.to_vec();
    old.extend_from_slice(&0x0002_u16.to_le_bytes());
    old.push(0); // kind = binary
    old.extend_from_slice(&32u32.to_le_bytes()); // stride
    old.extend_from_slice(&0u32.to_le_bytes());  // count
    old.extend_from_slice(&0u32.to_le_bytes());  // live_count
    old.extend_from_slice(&0u32.to_le_bytes());  // tombstone_words=0
    let res = ResidentArrayStore::parse_sidecar(&old);
    assert!(matches!(res, Err(SynapseKitError::DecodingFailure(_))));

    let (_scratch, path) = tmp_path();
    fs::write(&path, &old).unwrap();
    let mut store = ResidentArrayStore::new_binary(&path);
    assert!(store.load().is_err(), "a rejected sidecar surfaces as a load error");
    assert_eq!(store.snapshot().count, 0, "and the store starts empty");
    assert!(store.generation_stamp().is_empty());
}

/// A sidecar written at format 0x0003 (the interleaved layout, one span
/// per model) is stale under 0x0004 even when everything else about it is
/// well formed: the version byte alone rejects it, `load` starts empty,
/// and the store above rebuilds it from the table on open. Nothing reads
/// an old sidecar's partition index.
#[test]
fn format_0x0003_sidecar_is_rejected_so_the_store_rebuilds_it() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    store.append(key("item-a"), engram_bytes(&Engram::new(1, 0, 0, 0))).unwrap();
    store.append(key("item-b"), engram_bytes(&Engram::new(2, 0, 0, 0))).unwrap();

    // The version field is the two bytes after the 4-byte magic.
    let mut old = fs::read(&path).unwrap();
    assert_eq!(&old[4..6], &VEC_VERSION.to_le_bytes(), "the file carries the current version");
    old[4..6].copy_from_slice(&0x0003_u16.to_le_bytes());
    assert!(matches!(
        ResidentArrayStore::parse_sidecar(&old),
        Err(SynapseKitError::DecodingFailure(_))
    ));

    fs::write(&path, &old).unwrap();
    let mut reopened = ResidentArrayStore::new_binary(&path);
    assert!(reopened.load().is_err(), "the stale file is a load error");
    assert_eq!(reopened.snapshot().count, 0, "and the store starts empty");
}

/// The partition index must be the model run table of the keys: a scan
/// trusts it to name each model's slots, so a well-formed sidecar whose
/// table disagrees with its keys is refused rather than scanned.
#[test]
fn parse_rejects_a_partition_index_that_is_not_the_keys_run_table() {
    let ka = VectorRecordKey::new("item-1", 0, "model-a", "1");
    let kb = VectorRecordKey::new("item-1", 0, "model-b", "1");
    let ka2 = VectorRecordKey::new("item-2", 0, "model-a", "1");
    // Keys interleave models (a, b, a): their true run table is three runs.
    let keys = vec![ka, kb, ka2];
    let truth = ResidentVectorArray::build_partitions(&keys);
    assert_eq!(truth.len(), 3);

    let make = |partitions: Vec<ModelPartitionEntry>| ResidentVectorArray {
        kind: VectorKind::Binary, stride: 32, count: 3,
        storage: vec![0u8; 96],
        keys: keys.clone(),
        model_partitions: partitions,
        tombstones: vec![0u64],
    };
    let (_scratch, path) = tmp_path();

    // The truth round-trips.
    ResidentArrayStore::write_sidecar(&make(truth.clone()), &GenerationStamp::new(), &path).unwrap();
    assert!(ResidentArrayStore::read_sidecar(&path).is_ok());

    // The 0x0003 shape: one first-to-last span per model, interleaved.
    let spans = vec![
        ModelPartitionEntry::new("model-a", 0, 3),
        ModelPartitionEntry::new("model-b", 1, 2),
    ];
    ResidentArrayStore::write_sidecar(&make(spans), &GenerationStamp::new(), &path).unwrap();
    assert!(matches!(
        ResidentArrayStore::read_sidecar(&path),
        Err(SynapseKitError::DecodingFailure(_))
    ), "a span table is not a run table");

    // Runs that do not tile [0, count).
    let gap = vec![
        ModelPartitionEntry::new("model-a", 0, 1),
        ModelPartitionEntry::new("model-b", 2, 3),
    ];
    ResidentArrayStore::write_sidecar(&make(gap), &GenerationStamp::new(), &path).unwrap();
    assert!(matches!(
        ResidentArrayStore::read_sidecar(&path),
        Err(SynapseKitError::DecodingFailure(_))
    ), "runs with a hole are refused");
}
