// codechi:test zit
//! The resident and binary indexes serve only the serving generation.

use super::*;

// ── Binary index rebuild must respect generation ─────────────────────────────
#[test]
fn cf7de0c_resident_rebuild_excludes_shadow_generation_vectors() {
    const MODEL: &str = "b4-model";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    // Write 3 serving-generation binary vectors.
    insert_serving(&store, MODEL, 3, 0xAAAA_0000);

    // Open a shadow generation.
    store
        .begin_shadow_generation(&[MODEL])
        .expect("begin shadow");

    // Write one shadow-gen binary vector. This lands in the vectors table at
    // shadow_gen, NOT in the resident index (shadow writes bypass resident
    // structures — they become visible only after publish).
    let shadow_engram = Engram::new(0xDEAD, 0xBEEF, 0, 0);
    store
        .add_vector("shadow-item-0", &shadow_engram, MODEL, "v2", FILED_AT + 1)
        .expect("add shadow binary");

    // Drop and reopen the store: clears the resident index. The next
    // find_nearest triggers ensure_index_built_locked which rebuilds from the
    // vectors table; only serving-generation rows may be loaded.
    drop(store);
    let store2 = open_store(&path);

    let results = store2
        .find_nearest(&shadow_engram, MODEL, 10)
        .expect("find_nearest");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    assert!(
        !ids.contains(&"shadow-item-0"),
        "B4 FAILED: shadow-gen vector 'shadow-item-0' surfaced in binary search after \
         reopen-triggered rebuild. Generation filter missing in \
         fetch_all_binary_records / sidecar_count_matches. ids={ids:?}"
    );

    // At least one serving item is reachable (index is non-empty).
    let any_serving = ids.iter().any(|id| id.starts_with("srv-"));
    assert!(
        any_serving || results.is_empty(),
        "Serving items should still be reachable or index is simply empty. ids={ids:?}"
    );
}

// ── Binary nearest after publish + reopen serves the serving generation ──────
//
// The binary query tags every match with the model's cached serving generation.
// After a cold reopen that cache is empty, but `find_nearest` builds the
// resident index first, and the build reads the whole `vector_generations`
// registry and fills the serving cache for every model with a row. The tag is
// therefore read after the cache holds the registry value.
#[test]
fn binary_nearest_serves_serving_generation_after_publish_and_reopen() {
    const MODEL: &str = "binary-reopen-gen-tag";
    let old: [(&str, Engram); 3] = [
        ("old-0", Engram::new(0xAAAA_0000, 0, 0, 0)),
        ("old-1", Engram::new(0xAAAA_1111, 0, 0, 0)),
        ("old-2", Engram::new(0xAAAA_2222, 0, 0, 0)),
    ];
    let new: [(&str, Engram); 2] = [
        ("new-0", Engram::new(0xBBBB_0000, 0xCCCC, 0, 0)),
        ("new-1", Engram::new(0xDDDD_0000, 0xEEEE, 0, 0)),
    ];
    let (_scratch, path) = tmp_db();

    let store = open_store(&path);
    for (id, e) in &old {
        store
            .add_vector(id, e, MODEL, "v1", FILED_AT)
            .expect("add generation-0 vector");
    }
    store
        .begin_shadow_generation(&[MODEL])
        .expect("begin shadow");
    for (id, e) in &new {
        store
            .add_vector(id, e, MODEL, "v2", FILED_AT + 1)
            .expect("add generation-1 vector");
    }
    store
        .publish_shadow_generation(&[MODEL])
        .expect("publish shadow");
    drop(store);

    // Cold reopen; the binary query is the first call on this store. The probe
    // is old-0's own engram, so old-0 would rank first if the generation-0 rows
    // were served.
    let store = open_store(&path);
    let results = store
        .find_nearest(&old[0].1, MODEL, 10)
        .expect("find_nearest after reopen");
    let mut ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
    ids.sort_unstable();
    let gens: Vec<i64> = results.iter().map(|r| r.generation).collect();

    assert_eq!(
        ids,
        vec!["new-0", "new-1"],
        "binary find_nearest after publish + reopen must return exactly the serving \
         rows; generations={gens:?}"
    );
    assert!(
        gens.iter().all(|&g| g == 1),
        "binary find_nearest after publish + reopen must tag every match with serving \
         generation 1; ids={ids:?} generations={gens:?}"
    );
}
