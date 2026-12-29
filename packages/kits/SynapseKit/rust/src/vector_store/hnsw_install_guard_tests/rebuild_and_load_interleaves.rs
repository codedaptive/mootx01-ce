// codechi:test zit
//! Install-guard tests: writes and deletes interleaved with a rebuild or load.

use super::*;

#[test]
fn batch_serving_float_write_abandons_overlapped_rebuild() {
    let (_scratch, store, _) = seed();
    let before = store.hnsw_build_count_for(MODEL);
    let stamp = store.hnsw_membership_stamp_now(MODEL).unwrap();
    let x = fresh_vector();
    let written = x.clone();
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, move |s| {
        s.add_payloads(&[shadow_input("batch-during-rebuild", &written)]).unwrap();
    });
    store.rebuild_hnsw_index(MODEL).unwrap();
    assert_ne!(store.hnsw_membership_stamp_now(MODEL).unwrap(), stamp);
    assert_eq!(store.hnsw_build_count_for(MODEL), before, "overtaken rebuild must abandon");
    let hits = store.find_nearest_float(&x, MODEL, COUNT + 1, FloatMetric::Cosine).unwrap();
    assert!(hits.iter().any(|h| h.item_id == "batch-during-rebuild" && h.distance == 0));
}

// ── Gate 1: write interleaved into a rebuild ─────────────────────────────

/// Gate 1: a write between a rebuild's table read and its install is served
/// by the installed graph.
#[test]
fn rebuild_keeps_interleaved_write() {
    let (_scratch, store, _) = seed();
    let x = fresh_vector();
    let written = x.clone();
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, move |s| {
        s.add_payload("written-during-rebuild", 0, &VectorPayload::from_f32(&written), MODEL, "1", FILED_AT)
            .expect("interleaved write");
    });
    store.rebuild_hnsw_index(MODEL).expect("rebuild");

    let hits = store.find_nearest_float(&x, MODEL, 5, FloatMetric::Cosine).expect("query");
    assert_eq!(hits.first().map(|h| h.item_id.as_str()), Some("written-during-rebuild"),
        "the write committed before the install must be the top hit of its own vector; got {:?}", ids(&hits));
    assert_served_from_graph(&store, "gate 1");
}

// ── Gate 2: write interleaved into a load ────────────────────────────────

/// Gate 2: a write between a load's table read and its install is served by
/// the installed graph.
#[test]
fn load_keeps_interleaved_write() {
    let (_scratch, store, vectors) = seed();
    let builds_before = store.hnsw_build_count_for(MODEL);
    // Drop the resident graph; the next cosine query loads the persisted topology.
    store.evict_float_indices();
    let x = fresh_vector();
    let written = x.clone();
    store.arm_hnsw_install_interleave(HnswInstallSite::Load, move |s| {
        s.add_payload("written-during-load", 0, &VectorPayload::from_f32(&written), MODEL, "1", FILED_AT)
            .expect("interleaved write");
    });
    // The first query runs the load and its interleaved write.
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("first query");

    let hits = store.find_nearest_float(&x, MODEL, 5, FloatMetric::Cosine).expect("query");
    assert_eq!(hits.first().map(|h| h.item_id.as_str()), Some("written-during-load"),
        "the write committed before the install must be the top hit of its own vector; got {:?}", ids(&hits));
    assert_served_from_graph(&store, "gate 2");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before,
        "gate 2: the graph must come from a load, never a rebuild");
}

// ── Gate 3: delete interleaved into a rebuild or a load ──────────────────

/// Gate 3a: a delete between a rebuild's table read and its install is not
/// served by the HNSW path.
#[test]
fn rebuild_drops_interleaved_delete() {
    let (_scratch, store, vectors) = seed();
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, |s| {
        s.delete_vector("item-7", MODEL).expect("interleaved delete");
    });
    store.rebuild_hnsw_index(MODEL).expect("rebuild");

    let hits = store.find_nearest_float(&vectors["item-7"], MODEL, COUNT, FloatMetric::Cosine).expect("query");
    assert!(!hits.is_empty(), "gate 3a: the live rows must still answer");
    assert!(!hits.iter().any(|h| h.item_id == "item-7"),
        "the row deleted before the install must not be served; got {:?}", ids(&hits));
    assert_served_from_graph(&store, "gate 3a");
}

/// Gate 3b: a delete between a load's table read and its install is not
/// served by the HNSW path.
#[test]
fn load_drops_interleaved_delete() {
    let (_scratch, store, vectors) = seed();
    store.evict_float_indices();
    store.arm_hnsw_install_interleave(HnswInstallSite::Load, |s| {
        s.delete_vector("item-7", MODEL).expect("interleaved delete");
    });
    // The first query runs the load and its interleaved delete.
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("first query");

    let hits = store.find_nearest_float(&vectors["item-7"], MODEL, COUNT, FloatMetric::Cosine).expect("query");
    assert!(!hits.is_empty(), "gate 3b: the live rows must still answer");
    assert!(!hits.iter().any(|h| h.item_id == "item-7"),
        "the row deleted before the install must not be served; got {:?}", ids(&hits));
    assert_served_from_graph(&store, "gate 3b");
}

// ── Gate 4: a load never replaces a newer graph ──────────────────────────

/// Gate 4: a load does not replace a graph a rebuild installed while the
/// load was reading.
#[test]
fn load_does_not_replace_newer_graph() {
    let (_scratch, store, vectors) = seed();
    // The persisted topology still holds item-7 after the delete; a load
    // re-creates it as a placeholder node, so the load's graph has one node
    // more than a rebuild over the live rows.
    store.delete_vector("item-7", MODEL).expect("delete");
    store.arm_hnsw_install_interleave(HnswInstallSite::Load, |s| {
        s.rebuild_hnsw_index(MODEL).expect("interleaved rebuild");
    });
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("query");

    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((COUNT - 1, COUNT - 1)),
        "the rebuild's graph (19 nodes, all live) must stay resident, not the load's (20 nodes, one placeholder)");
}

#[test]
fn rebuild_installs_despite_its_own_queued_writes() {
    let storage: Arc<dyn Storage> =
        Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = VectorStore::open_with_hnsw_threshold(storage, THRESHOLD).expect("open store");
    let (_release, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    store.set_commit_worker_entry_hold_for_testing(Some(Arc::new(move || {
        let _ = held.lock().expect("worker hold").recv();
    })));
    let mut rng = SplitMix64 { state: 0x0330_2026_1224_B13D };
    for i in 0..COUNT {
        store.add_payload(&format!("item-{i}"), 0, &VectorPayload::from_f32(&rng.unit_vector()), MODEL, "1", FILED_AT)
            .expect("float row");
    }
    let builds_before = store.hnsw_build_count_for(MODEL);
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, |s| {
        s.peak_shadow_storage_bytes(MODEL);
    });

    store.rebuild_hnsw_index(MODEL).expect("rebuild");

    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before + 1,
        "the store's own writes, committed before the rebuild, must not abandon it");
    assert!(store.hnsw_index_resident(MODEL), "the rebuilt graph must be resident");
}
