// codechi:test zit
//! Appends that copy no resident array.

use super::*;

// ── Append without copying the resident array ─────────────────────────

fn wire(seed: u64) -> Vec<u8> {
    engram_bytes(&Engram::new(seed, seed.wrapping_mul(3), seed.wrapping_mul(5), seed.wrapping_mul(7)))
}

fn rec(i: u64) -> (VectorRecordKey, Vec<u8>) {
    (key(&format!("item-{i}")), wire(i + 1))
}

/// Appending K batches to a store whose array a `BruteForceIndex` serves
/// clones the array zero times, and the index serves the appended array.
#[test]
fn append_while_index_follows_the_cell_clones_nothing() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    let seed: Vec<_> = (0..4_000).map(rec).collect();
    store.append_batch_deferred(&seed).unwrap();
    let mut index = BruteForceIndex::new();
    // The index first holds its own snapshot, as after a load or rebuild.
    index.replace_array(store.snapshot());
    index.follow(store.resident_cell());

    let before = crate::engine::resident::array_clone_count();
    for i in 4_000..4_100 {
        store.append_batch_deferred(&[rec(i)]).unwrap();
    }
    assert_eq!(
        crate::engine::resident::array_clone_count() - before,
        0,
        "an append must not clone the resident array"
    );
    let served = index.array();
    assert_eq!(served.count, 4_100);
    assert_eq!(served.keys[4_099], key("item-4099"));
    // Searching sees the appended slot.
    drop(served);
    let probe = engram_payload(&Engram::new(4_100, 4_100 * 3, 4_100 * 5, 4_100 * 7));
    let hits = index.search(&probe, DenseMetric::HAMMING, 1, None).unwrap();
    assert_eq!(hits[0].key, key("item-4099"));
    assert_eq!(hits[0].raw_distance, 0);
}

/// Searches that overlap appends each see one consistent array: the seed
/// vectors are always present with exact distances, and no search sees a
/// count that is not a whole number of appended batches.
#[test]
fn search_during_append_sees_a_consistent_array() {
    use std::sync::Arc;
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    let seed_count = 2_000u64;
    let seed: Vec<_> = (0..seed_count).map(rec).collect();
    store.append_batch_deferred(&seed).unwrap();
    let mut index = BruteForceIndex::new();
    index.follow(store.resident_cell());
    let index = Arc::new(index);

    let batch = 10u64;
    let batches = 60u64;
    let readers: Vec<_> = (0..3)
        .map(|_| {
            let index = Arc::clone(&index);
            std::thread::spawn(move || {
                let probe = engram_payload(&Engram::new(1, 3, 5, 7));
                for _ in 0..40 {
                    let hits = index.search(&probe, DenseMetric::HAMMING, 5, None).unwrap();
                    assert_eq!(hits.len(), 5);
                    assert_eq!(hits[0].key, key("item-0"));
                    assert_eq!(hits[0].raw_distance, 0);
                    let view = index.array();
                    assert_eq!((view.count as u64 - seed_count) % batch, 0);
                    assert_eq!(view.keys.len(), view.count);
                    assert_eq!(view.storage.len(), view.count * view.stride);
                }
            })
        })
        .collect();
    for b in 0..batches {
        let first = seed_count + b * batch;
        let records: Vec<_> = (first..first + batch).map(rec).collect();
        store.append_batch_deferred(&records).unwrap();
    }
    for r in readers {
        r.join().unwrap();
    }
    assert_eq!(index.array().count as u64, seed_count + batches * batch);
}
