// codechi:test zit
//! rebuild_from and reopen, live counts after tombstones, and stale detection.

use super::*;

// ── rebuild_from → reopen ─────────────────────────────────────────────

#[test]
fn rebuild_from_and_reopen_match() {
    let (_scratch, path) = tmp_path();
    let records: Vec<(VectorRecordKey, Vec<u8>)> = vec![
        (key("item-a"), engram_bytes(&Engram::new(1, 0, 0, 0))),
        (key("item-b"), engram_bytes(&Engram::new(3, 0, 0, 0))),
    ];
    let mut sorted = records.clone();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));

    let stamp: GenerationStamp = [("m1".to_string(), 7_i64)].into_iter().collect();
    let mut store1 = ResidentArrayStore::new_binary(&path);
    store1.rebuild_from(&sorted, stamp.clone()).unwrap();
    let snap1 = store1.snapshot();

    let mut store2 = ResidentArrayStore::new_binary(&path);
    store2.load().unwrap();
    let snap2 = store2.snapshot();
    assert_eq!(store2.generation_stamp(), &stamp, "the reopened store carries the stamp");

    assert_eq!(snap1.count, snap2.count);
    assert_eq!(snap1.storage, snap2.storage);
    assert_eq!(snap1.keys, snap2.keys);
}

// ── Stale detection uses live_count, not total slot count ─────────

/// live_count after tombstone is correct.
///
/// Write 4 vectors, tombstone 2. count must remain 4 (total slots,
/// no auto-compact since ratio=0.5 but threshold=1.0 in this test).
/// live_count must become 2. After reload, the same values hold.
#[test]
fn live_count_after_tombstone_is_correct() {
    let (_scratch, path) = tmp_path();
    // High threshold = never auto-compact, so tombstoned slots stay.
    let mut store = ResidentArrayStore::new(
        &path, VectorKind::Binary, 32, 1.0,
    );
    let keys_vec: Vec<VectorRecordKey> = (1..=4)
        .map(|i| VectorRecordKey::new(format!("item-{i}"), 0, "m1", "1"))
        .collect();
    let engrams: Vec<Engram> = (1u64..=4).map(|i| Engram::new(i, 0, 0, 0)).collect();

    for (k, e) in keys_vec.iter().zip(engrams.iter()) {
        store.append(k.clone(), engram_bytes(e)).unwrap();
    }
    // Tombstone items at index 0 and 2.
    store.tombstone(&keys_vec[0]).unwrap();
    store.tombstone(&keys_vec[2]).unwrap();

    let snap = store.snapshot();
    assert_eq!(snap.count, 4, "total slots: 4 allocated, 2 tombstoned");
    assert_eq!(snap.live_count(), 2, "live slots: 2 of 4 survive");

    // Reload from disk: live_count must match.
    let mut store2 = ResidentArrayStore::new(&path, VectorKind::Binary, 32, 1.0);
    store2.load().unwrap();
    let snap2 = store2.snapshot();
    assert_eq!(snap2.count, 4, "reloaded total count");
    assert_eq!(snap2.live_count(), 2, "reloaded live_count from bitmap");
}

/// Per-row eager `append` writes the sidecar
/// once PER ROW (the O(N²) disease), whereas `append_batch` writes it
/// ONCE for the whole batch. This is the structural contrast the
/// import-scale regression guards against — a per-row import of N rows
/// costs N sidecar writes; the batch path costs 1.
#[test]
fn append_batch_writes_sidecar_once_vs_per_row_append() {
    let n = 64usize;

    // Per-row eager append: N sidecar writes.
    let (_scratch_eager, path_eager) = tmp_path();
    let mut eager = ResidentArrayStore::new_binary(&path_eager);
    for i in 0..n {
        eager
            .append(key(&format!("item-{i}")), engram_bytes(&Engram::new(i as u64, 0, 0, 0)))
            .unwrap();
    }
    assert_eq!(
        eager.sidecar_write_count(),
        n,
        "per-row eager append must write the sidecar once per row (old O(N²) shape)"
    );

    // One batch: exactly one sidecar write.
    let (_scratch_batch, path_batch) = tmp_path();
    let mut batched = ResidentArrayStore::new_binary(&path_batch);
    let records: Vec<(VectorRecordKey, Vec<u8>)> = (0..n)
        .map(|i| (key(&format!("item-{i}")), engram_bytes(&Engram::new(i as u64, 0, 0, 0))))
        .collect();
    batched.append_batch(&records).unwrap();
    assert_eq!(
        batched.sidecar_write_count(),
        1,
        "append_batch must write the sidecar exactly once for the whole batch"
    );

    // Both produce the same live count.
    assert_eq!(eager.snapshot().live_count(), n);
    assert_eq!(batched.snapshot().live_count(), n);
}

/// live_count vs table count stale detection logic.
///
/// Build a sidecar with 2 live slots. live_count() == 2.
/// Simulated table count of 2 → not stale.
/// Simulated table count of 3 → stale (rebuild fires).
#[test]
fn live_count_vs_table_count_stale_detection_logic() {
    let (_scratch, path) = tmp_path();
    let records: Vec<(VectorRecordKey, Vec<u8>)> = vec![
        (key("item-a"), engram_bytes(&Engram::new(1, 0, 0, 0))),
        (key("item-b"), engram_bytes(&Engram::new(2, 0, 0, 0))),
    ];
    let arr = ResidentArrayStore::build_array(&records, VectorKind::Binary, 32);
    ResidentArrayStore::write_sidecar(&arr, &GenerationStamp::new(), &path).unwrap();

    let (loaded, _) = ResidentArrayStore::read_sidecar(&path).unwrap();
    assert_eq!(loaded.count, 2);
    assert_eq!(loaded.live_count(), 2);

    // Case A: table also has 2 live rows → not stale.
    let table_count_a: usize = 2;
    assert_eq!(loaded.live_count(), table_count_a, "live-vs-live: not stale");

    // Case B: table has 3 live rows → stale (row added out-of-band).
    let table_count_b: usize = 3;
    assert_ne!(loaded.live_count(), table_count_b, "live-vs-live: stale when diverge");
}
