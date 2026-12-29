// codechi:test zit
//! A write after reopen survives reclaim and is served after publish.

use super::*;

// ── A building shadow survives reclaim across a reopen ───────────────────────
//
// A shadow left 'building' by a previous process is still active. A
// write on the reopened store routes into it, reclaim keeps its rows, a write
// after the reclaim still routes into it, and once published both writes are
// served at the shadow's generation (1).
#[test]
fn write_after_reopen_survives_reclaim_and_is_served_after_publish() {
    const MODEL: &str = "float-reclaim-building-shadow";
    const BEFORE: &str = "late-before-reclaim";
    const AFTER: &str = "late-after-reclaim";
    const BEFORE_VEC: [f32; 4] = [0.9, 0.0, 0.1, 0.4];
    const AFTER_VEC: [f32; 4] = [0.0, 0.6, 0.0, 0.8];
    let (_scratch, path) = tmp_db();

    // Serving rows at generation 0, then a shadow (generation 1) that this
    // session neither publishes nor abandons.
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
    assert_eq!(
        raw_generations_for_item(&storage, MODEL, BEFORE),
        vec![1],
        "precondition failed: the first write after the reopen must route into the \
         building shadow (generation 1)"
    );

    // hnsw_graph rows at the serving generation (0), the building shadow (1)
    // and a generation that is neither (7). The unbounded reclaim must delete
    // only the last: the shadow's graph rows are in the keep-set like its
    // vectors rows.
    seed_hnsw_graph_row(&storage, MODEL, 0, 0);
    seed_hnsw_graph_row(&storage, MODEL, 1, 1);
    seed_hnsw_graph_row(&storage, MODEL, 2, 7);

    store
        .reclaim_superseded_generations(None)
        .expect("reclaim");

    let mut problems = Vec::new();
    let graph_raw = raw_hnsw_graph_generations(&storage, MODEL);
    if graph_raw != vec![0, 1] {
        problems.push(format!(
            "hnsw_graph table: reclaim must keep the serving (0) and building shadow (1) \
             rows and delete the superseded one (7). raw generations={graph_raw:?}"
        ));
    }
    let before_raw = raw_generations_for_item(&storage, MODEL, BEFORE);
    if before_raw != vec![1] {
        problems.push(format!(
            "vectors table: {BEFORE} must survive reclaim at generation 1. \
             raw generations={before_raw:?}"
        ));
    }
    let registry = registry_shadow(&storage, MODEL);
    if registry != Some((1, "building".to_string())) {
        problems.push(format!(
            "registry must still record building shadow 1 after reclaim; got {registry:?}"
        ));
    }

    add_float(&store, AFTER, &AFTER_VEC, MODEL, "v2");
    let after_raw = raw_generations_for_item(&storage, MODEL, AFTER);
    if after_raw != vec![1] {
        problems.push(format!(
            "vectors table: {AFTER} must route into the building shadow (generation 1). \
             raw generations={after_raw:?}"
        ));
    }

    store
        .publish_shadow_generation(&[MODEL])
        .expect("publish shadow");
    for (item, vec) in [(BEFORE, BEFORE_VEC), (AFTER, AFTER_VEC)] {
        let results = store
            .find_nearest_float(&vec, MODEL, 10, FloatMetric::Cosine)
            .expect("find_nearest_float after publish");
        let served = served_generation(&results, item);
        if served != Some(1) {
            let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
            problems.push(format!(
                "find_nearest_float after publish: {item} must be returned with generation 1. \
                 served={served:?} ids={ids:?}"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "RECLAIM SHADOW GUARD REGRESSION: reclaim deleted a building shadow left by a \
         previous process.\n  {}",
        problems.join("\n  ")
    );
}
