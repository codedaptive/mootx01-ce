// codechi:test zit
//! Abandon after reopen ends the building shadow; writes land at serving.

use super::*;

// ── An explicit abandon after a reopen ends the building shadow ──────────────
//
// Reclaim keeps the building shadow; abandon_shadow_generation ends it. Its rows
// are deleted and the caches drop it; the registry retains its number as 'abandoned'.
// The next write lands at the serving generation (0) and is served there, and a
// later reclaim leaves no vector row at the abandoned generation.
#[test]
fn abandon_after_reopen_ends_building_shadow_and_writes_land_at_serving() {
    const MODEL: &str = "float-abandon-building-shadow";
    const BEFORE: &str = "late-before-abandon";
    const AFTER: &str = "late-after-abandon";
    const BEFORE_VEC: [f32; 4] = [0.9, 0.0, 0.1, 0.4];
    const AFTER_VEC: [f32; 4] = [0.0, 0.6, 0.0, 0.8];
    let (_scratch, path) = tmp_db();

    let store = open_store(&path);
    for (id, v) in OLD_ROWS {
        add_float(&store, id, &v, MODEL, "v1");
    }
    store
        .begin_shadow_generation(&[MODEL])
        .expect("begin shadow");
    drop(store);

    let (store, storage) = open_store_with_storage(&path);

    add_float(&store, BEFORE, &BEFORE_VEC, MODEL, "v2");
    store
        .reclaim_superseded_generations(None)
        .expect("reclaim before abandon");
    assert_eq!(
        raw_generations_for_item(&storage, MODEL, BEFORE),
        vec![1],
        "precondition failed: reclaim must keep the building shadow's row"
    );

    let abandoned = store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    assert_eq!(abandoned.get(MODEL).copied(), Some(1));
    assert_eq!(
        registry_shadow(&storage, MODEL),
        Some((1, "abandoned".to_string())),
        "abandon must record shadow 1 as 'abandoned' in the registry"
    );

    add_float(&store, AFTER, &AFTER_VEC, MODEL, "v2");
    store
        .reclaim_superseded_generations(None)
        .expect("reclaim after abandon");

    let raw = raw_generations_for_item(&storage, MODEL, AFTER);
    let results = store
        .find_nearest_float(&AFTER_VEC, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float after abandon");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
    let served = served_generation(&results, AFTER);

    let mut problems = Vec::new();
    if raw != vec![0] {
        problems.push(format!(
            "vectors table: the {AFTER} row must be written at serving generation 0. \
             raw generations={raw:?}"
        ));
    }
    if served != Some(0) {
        problems.push(format!(
            "find_nearest_float: {AFTER} must be returned with generation 0. \
             served={served:?} ids={ids:?}"
        ));
    }
    if !raw_generations_for_item(&storage, MODEL, BEFORE).is_empty() {
        problems.push(format!("no {BEFORE} row may remain after abandon and reclaim"));
    }
    assert!(
        problems.is_empty(),
        "ABANDON REGRESSION: an explicit abandon after a reopen did not end the \
         building shadow.\n  {}",
        problems.join("\n  ")
    );
}
