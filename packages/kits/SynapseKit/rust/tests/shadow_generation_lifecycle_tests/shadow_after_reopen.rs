// codechi:test zit
//! An open shadow after reopen: writes land in it, and it is listed as building.

use super::*;

// ── add_payload after reopen during an open shadow writes into the shadow ────
//
// A shadow opened before a crash or reopen stays 'building' in the registry.
// Open and reopen never reclaim or abandon it, so the reopened store must route
// a new write into that shadow generation (1), not the serving generation (0),
// and the write must stay invisible until publish.
#[test]
fn add_payload_after_reopen_with_open_shadow_lands_in_shadow() {
    const MODEL: &str = "float-reopen-open-shadow";
    const LATE: &str = "late-s";
    const LATE_VEC: [f32; 4] = [0.9, 0.0, 0.1, 0.4];
    let (_scratch, path) = tmp_db();

    // Serving rows at generation 0, then an open shadow with no rows yet.
    let store = open_store(&path);
    for (id, v) in OLD_ROWS {
        add_float(&store, id, &v, MODEL, "v1");
    }
    store
        .begin_shadow_generation(&[MODEL])
        .expect("begin shadow");
    drop(store);

    // Cold reopen. The registry still records the building shadow; the
    // in-memory caches are empty.
    let (store, storage) = open_store_with_storage(&path);
    assert_eq!(
        registry_shadow(&storage, MODEL),
        Some((1, "building".to_string())),
        "precondition failed: the registry must still record the building shadow \
         (generation 1) after a reopen"
    );

    // The first write after the reopen, before any read on this store.
    add_float(&store, LATE, &LATE_VEC, MODEL, "v2");

    let raw = raw_generations_for_item(&storage, MODEL, LATE);
    let results = store
        .find_nearest_float(&LATE_VEC, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float before publish");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    let mut problems = Vec::new();
    if raw != vec![1] {
        problems.push(format!(
            "vectors table: the late-s row must be written into the open shadow \
             (generation 1). raw generations={raw:?}"
        ));
    }
    if ids.contains(&LATE) {
        problems.push(format!(
            "find_nearest_float before publish returned the shadow row late-s. ids={ids:?}"
        ));
    }
    // Non-vacuity: the serving rows must still answer, so the absence of late-s
    // above reflects shadow routing and not an empty result set.
    if !ids.iter().any(|id| id.starts_with("old-")) {
        problems.push(format!(
            "find_nearest_float returned no serving row before publish. ids={ids:?}"
        ));
    }
    assert!(
        problems.is_empty(),
        "FLOAT SHADOW ROUTING REGRESSION: add_payload after a cold reopen with an open \
         shadow did not route into the building shadow.\n  {}",
        problems.join("\n  ")
    );
}

// ── The owning re-embed job finds an unfinished build after a reopen ─────────
//
// Reclaim never ends a building shadow, so the re-embed job that owns the build
// must find it after a restart and end it. `building_shadow_generations` reads
// the registry, so it lists a build begun by the previous process. The job
// resumes one build (writes, then publish) and abandons the other; afterwards
// none is listed.
#[test]
fn building_shadow_generations_lists_unfinished_builds_after_reopen() {
    const RESUMED: &str = "discover-resumed";
    const ABANDONED: &str = "discover-abandoned";
    const IDLE: &str = "discover-idle";
    const RESUME_VEC: [f32; 4] = [0.9, 0.0, 0.1, 0.4];
    let (_scratch, path) = tmp_db();

    let store = open_store(&path);
    for model in [RESUMED, ABANDONED, IDLE] {
        for (id, v) in OLD_ROWS {
            add_float(&store, id, &v, model, "v1");
        }
    }
    store
        .begin_shadow_generation(&[RESUMED, ABANDONED])
        .expect("begin shadows");
    drop(store);

    let (store, storage) = open_store_with_storage(&path);
    let found = store
        .building_shadow_generations()
        .expect("list building shadows after reopen");
    let expected: std::collections::HashMap<String, i64> =
        [(RESUMED.to_string(), 1), (ABANDONED.to_string(), 1)].into_iter().collect();
    assert_eq!(
        found, expected,
        "after a reopen the registry's building shadows must be listed; the idle \
         model has no shadow"
    );

    // Resume RESUMED: the write routes into its shadow and publish promotes it.
    add_float(&store, "resumed-row", &RESUME_VEC, RESUMED, "v2");
    store
        .publish_shadow_generation(&[RESUMED])
        .expect("publish resumed build");
    // End ABANDONED.
    store
        .abandon_shadow_generation(&[ABANDONED])
        .expect("abandon unfinished build");

    assert!(
        store
            .building_shadow_generations()
            .expect("list building shadows after the job ends them")
            .is_empty(),
        "no building shadow may be listed once publish and abandon end them"
    );
    let results = store
        .find_nearest_float(&RESUME_VEC, RESUMED, 10, FloatMetric::Cosine)
        .expect("find_nearest_float after resume");
    assert_eq!(served_generation(&results, "resumed-row"), Some(1));
    assert_eq!(
        registry_shadow(&storage, ABANDONED),
        Some((1, "abandoned".to_string())),
        "abandon must record shadow 1 as 'abandoned' in the registry"
    );
}
