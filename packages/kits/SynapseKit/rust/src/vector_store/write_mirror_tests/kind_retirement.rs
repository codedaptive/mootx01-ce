// codechi:test zit
//! Write-mirror tests: a change of kind retires the other lane.

use super::*;

/// Gate 3a: `add_payload` binary over float leaves the old float unserved and
/// moves the epoch.
#[test]
fn binary_over_float_retires_float() {
    let (_scratch, store, vectors) = seed_graph();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_payload(KEY, 0, &VectorPayload::from_engram(&engram(3)), MODEL, "1", FILED_AT)
        .expect("binary write");
    assert_float_retired(&store, &vectors[KEY], stamp, "gate 3a");
}

/// Gate 3b: `add_payload` float over binary leaves the old engram unserved and
/// moves the epoch.
#[test]
fn float_over_binary_retires_binary() {
    let (_scratch, store) = seed_binary();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_payload(KEY, 0, &VectorPayload::from_f32(&vector_a()), MODEL, "1", FILED_AT)
        .expect("float write");
    assert_binary_retired(&store, stamp, "gate 3b");
}

/// Gate 3c: `add_payloads` binary over float leaves the old float unserved
/// and moves the epoch.
#[test]
fn batch_binary_over_float_retires_float() {
    let (_scratch, store, vectors) = seed_graph();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_payloads(&[input(VectorPayload::from_engram(&engram(3)))]).expect("binary batch");
    assert_float_retired(&store, &vectors[KEY], stamp, "gate 3c");
}

/// Gate 3d: `add_payloads` float over binary leaves the old engram unserved
/// and moves the epoch.
#[test]
fn batch_float_over_binary_retires_binary() {
    let (_scratch, store) = seed_binary();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_payloads(&[input(VectorPayload::from_f32(&vector_a()))]).expect("float batch");
    assert_binary_retired(&store, stamp, "gate 3d");
}

/// Gate 3e: `add_vectors` over float leaves the old float unserved and moves
/// the epoch.
#[test]
fn engram_batch_over_float_retires_float() {
    let (_scratch, store, vectors) = seed_graph();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_vectors(&[(KEY.to_string(), engram(3))], MODEL, "1", FILED_AT).expect("engram batch");
    assert_float_retired(&store, &vectors[KEY], stamp, "gate 3e");
}

/// Gate 3f: `add_payload` binary over float below the HNSW threshold leaves
/// the old float unserved by the exact index and moves the epoch.
#[test]
fn binary_over_float_retires_float_exact_index() {
    let (_scratch, store, vectors) = seed_exact();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    store.add_payload(KEY, 0, &VectorPayload::from_engram(&engram(3)), MODEL, "1", FILED_AT)
        .expect("binary write");
    assert_float_retired(&store, &vectors[KEY], stamp, "gate 3f");
    assert!(store.float_index_resident(MODEL), "gate 3f: the exact index must answer the queries");
    assert!(!store.hnsw_index_resident(MODEL), "gate 3f: below the threshold no graph may answer");
}

/// Gate 3g: `add_payload` binary over float between a rebuild's table read
/// and its install abandons the rebuild and leaves the old float unserved.
#[test]
fn binary_over_float_abandons_interleaved_rebuild() {
    let (_scratch, store, vectors) = seed_graph();
    let stamp = store.hnsw_membership_stamp_now(MODEL).expect("stamp");
    let builds_before = store.hnsw_build_count_for(MODEL);
    // The rebuild reads the table while the key still holds its float; the
    // binary write commits and mirrors before the rebuild installs.
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, |s| {
        s.add_payload(KEY, 0, &VectorPayload::from_engram(&engram(3)), MODEL, "1", FILED_AT)
            .expect("interleaved binary write");
    });
    store.rebuild_hnsw_index(MODEL).expect("rebuild");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before,
        "gate 3g: the rebuild that read the float before the binary write must abandon its install");
    assert!(!store.hnsw_index_resident(MODEL), "gate 3g: the abandoned rebuild must leave no graph resident");
    // The next queries: cosine loads the persisted topology, in which the
    // key's node has no serving float row, and L2 builds the exact index.
    assert_float_retired(&store, &vectors[KEY], stamp, "gate 3g");
    assert_served_from_graph(&store, "gate 3g");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before,
        "gate 3g: the graph that answered must come from a load, never a rebuild");
}

// ── Gate 4: one live slot per key ────────────────────────────────

/// Gate 4: a second write to the key, interleaved at the first write's
/// commit, leaves one live slot at the key and the live float count
/// unchanged.
#[test]
fn interleaved_remove_add_leaves_one_live_slot() {
    let (_scratch, store, _) = seed_exact();
    let live_before = live_float_count(&store);
    write_interleaved(&store);
    assert_eq!(store.float_index_live_slot_count(KEY, 0, MODEL), Some(1),
        "gate 4: the key must hold one live slot in the float index");
    assert_eq!(live_float_count(&store), live_before,
        "gate 4: two replacements of a live key must leave the live float count unchanged");
    assert_serves_b(&store, FloatMetric::L2, "gate 4");
}
