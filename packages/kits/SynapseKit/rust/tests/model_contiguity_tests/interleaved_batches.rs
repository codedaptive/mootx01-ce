// codechi:test zit
//! Interleaved memory-only batches, deferred windows and back-pressure flushes keep
//! one run per model.

use super::*;

/// The slot layout a memory-only store holds after interleaved batches: one
/// run per model, models in UTF-8 order, each model's records in the order
/// they arrived. The Swift port lays the same records out the same way, so
/// `model_scan_slot_count` and the slot order agree across ports.
fn expect_grouped_by_model(
    snap: &synapsekit::engine::resident::ResidentVectorArray,
    items: usize,
) {
    assert_eq!(snap.count, items * MODELS.len());
    assert!((0..snap.count).all(|i| !snap.is_tombstoned(i)), "the array holds the live records only");
    assert_eq!(
        snap.model_partitions.len(),
        MODELS.len(),
        "{} runs for {} models",
        snap.model_partitions.len(),
        MODELS.len()
    );
    assert!(!snap.is_fragmented());
    for model in MODELS {
        assert_eq!(snap.model_runs(model).count(), 1, "{model} is one run");
        assert_eq!(snap.model_scan_slot_count(model), items);
        assert!(scan_visits_only(snap, model));
    }
    let mut models = MODELS.to_vec();
    models.sort();
    let expected: Vec<String> = models
        .iter()
        .flat_map(|model| (0..items).map(move |i| format!("{model}/item-{i:05}")))
        .collect();
    let actual: Vec<String> =
        snap.keys.iter().map(|k| format!("{}/{}", k.model_id, k.item_id)).collect();
    assert_eq!(actual, expected);
}

/// A memory-only store whose index is already built, fed batches that
/// interleave three models by item: every merge regroups the array, so the
/// run table stays at one run per model however many batches arrive.
#[test]
fn interleaved_memory_only_batches_keep_one_run_per_model() {
    let store = VectorStore::new(memory_storage(), None);
    // The first query builds the (empty) resident index, so each batch below
    // is merged into a built array.
    store.find_nearest(&engram(0), MODELS[0], 1).expect("query");

    let items = 90usize;
    for first in (0..items).step_by(30) {
        store.add_payloads(&interleaved_inputs(first..first + 30)).expect("add batch");
        let snap = store.resident_snapshot_for_testing();
        assert_eq!(
            snap.model_partitions.len(),
            MODELS.len(),
            "after the batch from item {first}: {} runs",
            snap.model_partitions.len()
        );
    }

    expect_grouped_by_model(&store.resident_snapshot_for_testing(), items);
}

/// The same interleaved batches inside a deferred window. Their total is
/// above the incremental publication limit, so the publish merges the whole
/// window into the array in one pass; that merge lays the array out by model
/// too.
#[test]
fn interleaved_memory_only_deferred_window_keeps_one_run_per_model() {
    let store = VectorStore::new(memory_storage(), None);

    let items = 90usize;
    store.begin_deferred_index().expect("begin window");
    for first in (0..items).step_by(30) {
        store.add_payloads(&interleaved_inputs(first..first + 30)).expect("add batch");
    }
    store.publish_resident_index().expect("publish");

    expect_grouped_by_model(&store.resident_snapshot_for_testing(), items);
}

/// The deferred buffer's back-pressure flush merges mid-window; the array it
/// leaves is laid out by model as well.
#[test]
fn interleaved_memory_only_back_pressure_flush_keeps_one_run_per_model() {
    // Two batches of 90 records pass the 100-record limit, so the second
    // add_payloads flushes the buffer.
    let store = VectorStore::new_with_deferred_limit(
        memory_storage(),
        None,
        50_000,
        MIHBandCount::M16,
        100,
    );

    let items = 60usize;
    store.begin_deferred_index().expect("begin window");
    for first in (0..items).step_by(30) {
        store.add_payloads(&interleaved_inputs(first..first + 30)).expect("add batch");
    }

    expect_grouped_by_model(&store.resident_snapshot_for_testing(), items);
}
