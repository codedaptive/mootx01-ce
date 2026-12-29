// codechi:test zit
//! The model-major layout of appends and compaction.

use super::*;

// ── Model-major layout ────────────────────────────────────────────────

fn key_of(item: &str, model: &str) -> VectorRecordKey {
    VectorRecordKey::new(item, 0, model, "1")
}

/// A batch whose records interleave models lands grouped by model, and
/// batches that follow extend each model's run table without disturbing
/// the slots already laid out.
#[test]
fn append_batch_groups_the_batch_by_model() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    let mut batch = Vec::new();
    for i in 0..4u64 {
        for model in ["model-b", "model-a"] {
            batch.push((
                key_of(&format!("item-{i}"), model),
                engram_bytes(&Engram::new(i, 0, 0, 0)),
            ));
        }
    }
    store.append_batch(&batch).unwrap();
    let snap = store.snapshot();
    let models: Vec<&str> = snap.keys.iter().map(|k| k.model_id.as_str()).collect();
    assert_eq!(
        models,
        ["model-a", "model-a", "model-a", "model-a", "model-b", "model-b", "model-b", "model-b"],
        "models in model_id order, each model's records in input order"
    );
    let items: Vec<&str> = snap.keys.iter().map(|k| k.item_id.as_str()).collect();
    assert_eq!(
        &items[..4], ["item-0", "item-1", "item-2", "item-3"],
        "within a model the batch's own order holds"
    );
    assert_eq!(snap.model_partitions, ResidentVectorArray::build_partitions(&snap.keys));
    assert_eq!(snap.model_scan_slot_count("model-a"), 4);
    assert_eq!(snap.model_scan_slot_count("model-b"), 4);

    // The file written by the batch reads back with the same layout.
    let mut reopened = ResidentArrayStore::new_binary(&path);
    reopened.load().unwrap();
    assert_eq!(reopened.snapshot().keys, snap.keys);
    assert_eq!(reopened.snapshot().model_partitions, snap.model_partitions);
}

/// `compact` drops tombstones and regroups every model into one run, in
/// (model_id, key) order, even when no slot was tombstoned.
#[test]
fn compact_regroups_scattered_runs_by_model() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    // Single appends alternate models: every append opens a new run.
    for i in 0..6u64 {
        let model = if i % 2 == 0 { "model-b" } else { "model-a" };
        store.append(key_of(&format!("item-{i}"), model), engram_bytes(&Engram::new(i, 0, 0, 0))).unwrap();
    }
    assert_eq!(store.snapshot().model_partitions.len(), 6);

    store.compact().unwrap();
    let snap = store.snapshot();
    assert_eq!(snap.count, 6);
    let models: Vec<&str> = snap.keys.iter().map(|k| k.model_id.as_str()).collect();
    assert_eq!(models, ["model-a", "model-a", "model-a", "model-b", "model-b", "model-b"]);
    assert_eq!(snap.model_partitions.len(), 2, "one run per model after compaction");
    assert_eq!(snap.model_partitions, ResidentVectorArray::build_partitions(&snap.keys));
}

/// A store whose models' runs scatter past the fragmentation bound compacts
/// itself: single appends alternating two models make one run per append,
/// and the append that passes the bound regroups the array.
#[test]
fn appends_that_scatter_the_runs_trigger_compaction() {
    let (_scratch, path) = tmp_path();
    let mut store = ResidentArrayStore::new_binary(&path);
    let appends = 200u64;
    for i in 0..appends {
        let model = if i % 2 == 0 { "model-b" } else { "model-a" };
        store.append(key_of(&format!("item-{i:04}"), model), engram_bytes(&Engram::new(i, 0, 0, 0))).unwrap();
    }
    let snap = store.snapshot();
    assert_eq!(snap.count, appends as usize, "compaction keeps every live record");
    assert!(
        snap.model_partitions.len() < appends as usize / 2,
        "{} runs for {} alternating appends: compaction must have regrouped",
        snap.model_partitions.len(), appends
    );
    assert!(!snap.is_fragmented());
    assert_eq!(snap.model_partitions, ResidentVectorArray::build_partitions(&snap.keys));
}
