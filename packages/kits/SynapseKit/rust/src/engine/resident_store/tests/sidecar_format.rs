// codechi:test zit
//! The sidecar byte format, tombstones and compaction, and heap parsing.

use super::*;

// ── Sidecar byte format round-trip ────────────────────────────────────

#[test]
fn sidecar_format_round_trip() {
    let e1 = Engram::new(0xDEAD_BEEF_CAFE_BABE, 0x0123_4567_89AB_CDEF,
                          0xFFFF_0000_FFFF_0000, 0x0000_FFFF_0000_FFFF);
    let e2 = Engram::new(0, 1, 2, 3);
    let k1 = VectorRecordKey::new("item-alpha", 0, "model-test", "v1");
    let k2 = VectorRecordKey::new("item-beta",  1, "model-test", "v1");
    let tombstones = vec![0u64];
    let partitions = ResidentVectorArray::build_partitions(&[k1.clone(), k2.clone()]);
    let original = ResidentVectorArray {
        kind: VectorKind::Binary, stride: 32, count: 2,
        storage: [engram_bytes(&e1), engram_bytes(&e2)].concat(),
        keys: vec![k1.clone(), k2.clone()],
        model_partitions: partitions,
        tombstones,
    };
    let (_scratch, path) = tmp_path();
    let stamp: GenerationStamp = [("model-test".to_string(), 3_i64)].into_iter().collect();
    ResidentArrayStore::write_sidecar(&original, &stamp, &path).unwrap();
    let (parsed, parsed_stamp) = ResidentArrayStore::read_sidecar(&path).unwrap();
    assert_eq!(parsed_stamp, stamp, "the serving-generation stamp round-trips");
    assert_eq!(parsed.kind, original.kind);
    assert_eq!(parsed.stride, original.stride);
    assert_eq!(parsed.count, original.count);
    assert_eq!(parsed.storage, original.storage);
    assert_eq!(parsed.tombstones, original.tombstones);
    assert_eq!(parsed.keys, original.keys);
}

// ── Tombstone + compaction ────────────────────────────────────────────

#[test]
fn tombstoned_record_absent_after_reopen() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    let ka = key("item-a");
    let kb = key("item-b");
    store.append(ka.clone(), engram_bytes(&Engram::new(0, 0, 0, 0))).unwrap();
    store.append(kb.clone(), engram_bytes(&Engram::new(1, 0, 0, 0))).unwrap();
    store.tombstone(&ka).unwrap();

    let mut store2 = ResidentArrayStore::new_binary(&path);
    store2.load().unwrap();
    let snap = store2.snapshot();
    // Count live slots.
    let live: Vec<usize> = (0..snap.count).filter(|&i| !snap.is_tombstoned(i)).collect();
    assert_eq!(live.len(), 1);
    assert_eq!(snap.keys[live[0]].item_id, "item-b");
}

#[test]
fn compaction_removes_tombstoned_slots() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    store.append(key("item-a"), engram_bytes(&Engram::new(5, 0, 0, 0))).unwrap();
    store.append(key("item-b"), engram_bytes(&Engram::new(3, 0, 0, 0))).unwrap();
    store.append(key("item-c"), engram_bytes(&Engram::new(1, 0, 0, 0))).unwrap();
    store.tombstone(&key("item-a")).unwrap();
    store.compact().unwrap();

    let snap = store.snapshot();
    assert_eq!(snap.count, 2);
    let any_dead = (0..snap.count).any(|i| snap.is_tombstoned(i));
    assert!(!any_dead);
}

// ── Heap parse equals file read ────────────────────────────────────────

#[test]
fn heap_parse_equals_file_read() {
    let (_scratch, path) = tmp_path();
    let e = Engram::new(0xABCD_EF01_2345_6789, 0, 0, 0);
    let k = VectorRecordKey::new("item-x", 0, "m1", "v2");
    let partitions = vec![ModelPartitionEntry::new("m1", 0, 1)];
    let arr = ResidentVectorArray {
        kind: VectorKind::Binary, stride: 32, count: 1,
        storage: engram_bytes(&e),
        keys: vec![k.clone()],
        model_partitions: partitions,
        tombstones: vec![0u64],
    };
    ResidentArrayStore::write_sidecar(&arr, &GenerationStamp::new(), &path).unwrap();
    let (via_file, _) = ResidentArrayStore::read_sidecar(&path).unwrap();
    let raw = fs::read(&path).unwrap();
    let (via_parse, _) = ResidentArrayStore::parse_sidecar(&raw).unwrap();
    assert_eq!(via_file.storage, via_parse.storage);
    assert_eq!(via_file.keys, via_parse.keys);
    assert_eq!(via_file.count, via_parse.count);
}
