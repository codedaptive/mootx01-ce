// codechi:test zit
//! A model-scoped scan touches only its own slots, with or without a sidecar, and
//! alternating single adds do not scatter it.

use super::*;

/// With a sidecar, three models filed in batches that interleave by item:
/// a scan scoped to a model visits exactly that model's slots.
#[test]
fn model_scoped_scan_touches_only_its_own_slots() {
    let scratch = scratch_dir();
    let storage = sqlite_storage(&scratch.path().join("contiguity.db"));
    let store = VectorStore::new(storage, Some(sidecar_path(scratch.path())));

    let items = 90usize;
    for first in (0..items).step_by(30) {
        store.add_payloads(&interleaved_inputs(first..first + 30)).expect("add batch");
    }
    // The first query builds the resident index.
    store.find_nearest(&engram(0), MODELS[0], 1).expect("query");

    let snap = store.resident_snapshot_for_testing();
    assert_eq!(snap.count, items * MODELS.len());
    for model in MODELS {
        assert_eq!(own_slots(&snap, model), items);
        assert_eq!(
            snap.model_scan_slot_count(model),
            items,
            "a scan scoped to {model} must visit its {items} slots, not the interleaved span"
        );
        assert!(scan_visits_only(&snap, model), "every slot scanned for {model} holds {model}");
    }
    assert_eq!(snap.model_scan_slot_count("model-absent"), 0);
}

/// Without a sidecar the resident array is built from the table and merged
/// batch by batch; the layout guarantee is the same.
#[test]
fn model_scoped_scan_touches_only_its_own_slots_without_sidecar() {
    let store = VectorStore::new(memory_storage(), None);

    let items = 90usize;
    for first in (0..items).step_by(30) {
        store.add_payloads(&interleaved_inputs(first..first + 30)).expect("add batch");
    }
    store.find_nearest(&engram(0), MODELS[0], 1).expect("query");

    let snap = store.resident_snapshot_for_testing();
    assert_eq!(snap.count, items * MODELS.len());
    for model in MODELS {
        assert_eq!(
            snap.model_scan_slot_count(model),
            items,
            "a scan scoped to {model} must visit its {items} slots, not the interleaved span"
        );
        assert!(scan_visits_only(&snap, model), "every slot scanned for {model} holds {model}");
    }
}

/// Single-record adds that alternate models open a run each. The store
/// regroups the array when the runs scatter, so a model-scoped scan still
/// visits only its own slots and walks a bounded number of runs.
#[test]
fn alternating_single_adds_do_not_scatter_a_model_scoped_scan() {
    let scratch = scratch_dir();
    let storage = sqlite_storage(&scratch.path().join("contiguity.db"));
    let store = VectorStore::new(storage, Some(sidecar_path(scratch.path())));

    // 100 alternating adds open 100 runs unless the store regroups: past the
    // 64-run floor, so `is_fragmented` below fails on a store that never
    // regroups. Each add is a table and sidecar write, so more adds only cost
    // time.
    let adds = 100usize;
    for i in 0..adds {
        let mut one = interleaved_inputs(i..i + 1);
        // One record per add, alternating between two models.
        one.retain(|r| r.model_id == MODELS[i % 2]);
        store.add_payloads(&one).expect("add one");
    }
    store.find_nearest(&engram(0), MODELS[0], 1).expect("query");

    let snap = store.resident_snapshot_for_testing();
    assert_eq!(snap.count, adds);
    assert!(!snap.is_fragmented(), "{} runs for {} slots", snap.model_partitions.len(), snap.count);
    for model in &MODELS[..2] {
        assert_eq!(snap.model_scan_slot_count(model), own_slots(&snap, model));
        assert!(scan_visits_only(&snap, model));
    }
    assert_eq!(snap.model_scan_slot_count(MODELS[2]), 0);
}
