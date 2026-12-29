// codechi:test zit
//! Float reads carry and serve the serving generation, after publish and reopen.

use super::*;

/// SPEC C-SIG: admitted float hits carry the published serving generation.
#[test]
fn admitted_float_hits_carry_the_serving_generation() {
    const MODEL: &str = "admitted-shadow";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);
    let generation = store.begin_shadow_generation(&[MODEL]).unwrap()[MODEL];
    assert!(generation > 0);
    for (id, vector) in [
        ("semantic-only", [0.99, 0.1, 0.0, 0.0]),
        ("out-of-scope", [1.0, 0.0, 0.0, 0.0]),
        ("noise-a", [0.0, 0.0, 1.0, 0.0]),
        ("noise-b", [0.0, 0.0, 0.0, 1.0]),
    ] {
        add_float(&store, id, &vector, MODEL, "1");
    }
    let query = |store: &VectorStore| store.find_nearest_float_accepting(
        &[1.0, 0.0, 0.0, 0.0], MODEL, 1, FloatMetric::Cosine, &|id| id != "out-of-scope",
    ).unwrap();
    assert!(query(&store).is_empty(), "shadow rows must not serve before publish");
    store.publish_shadow_generation(&[MODEL]).unwrap();
    let hits = query(&store);
    assert_eq!(hits.iter().map(|hit| (hit.item_id.as_str(), hit.generation)).collect::<Vec<_>>(),
        [("semantic-only", generation)]);
    drop(store);
    let store = open_store(&path);
    let hits = query(&store);
    assert_eq!(hits.iter().map(|hit| (hit.item_id.as_str(), hit.generation)).collect::<Vec<_>>(),
        [("semantic-only", generation)]);
}

// ── Nearest float query after publish + reopen serves the serving generation ─
//
// The probe is old-0's own vector. old-0 is a pre-publish row, so a query that
// reads generation 0 would rank it first. The post-publish serving set is new-*.
#[test]
fn float_nearest_serves_serving_generation_after_publish_and_reopen() {
    const MODEL: &str = "float-reopen-nearest";
    let (_scratch, path) = tmp_db();
    seed_then_publish(&path, MODEL);

    // Cold reopen: no float index and no generation cache exist yet.
    let store = open_store(&path);
    let probe = OLD_ROWS[0].1;
    let results = store
        .find_nearest_float(&probe, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float after reopen");

    let problems = serving_set_problems("find_nearest_float", &results);
    assert!(
        problems.is_empty(),
        "FLOAT REOPEN REGRESSION: the resident float index was built from the \
         empty serving-generation cache (generation 0), not from the registry's \
         serving generation 1.\n  {}",
        problems.join("\n  ")
    );
}

// ── Farthest float query after publish + reopen serves the serving generation ─
//
// Same setup as the nearest test: the farthest query must return the same
// serving set.
#[test]
fn float_farthest_serves_serving_generation_after_publish_and_reopen() {
    const MODEL: &str = "float-reopen-farthest";
    let (_scratch, path) = tmp_db();
    seed_then_publish(&path, MODEL);

    let store = open_store(&path);
    let probe = OLD_ROWS[0].1;
    let results = store
        .find_farthest_float(&probe, MODEL, 10, FloatMetric::Cosine)
        .expect("find_farthest_float after reopen");

    let problems = serving_set_problems("find_farthest_float", &results);
    assert!(
        problems.is_empty(),
        "FLOAT REOPEN REGRESSION: find_farthest_float after publish + reopen did not \
         report the serving generation.\n  {}",
        problems.join("\n  ")
    );
}

// ── Table-scan float queries report the serving generation ───────────────────
//
// On a DiskBacked store both queries run `float_scan_from_table`. That scan
// filters to the serving generation, and each match it returns must report the
// generation it served.
#[test]
fn float_table_scan_reports_serving_generation_after_publish() {
    const MODEL: &str = "float-reopen-table-scan";
    let (_scratch, path) = tmp_db();
    seed_then_publish(&path, MODEL);

    let store = open_store_disk_backed(&path);
    let probe = OLD_ROWS[0].1;
    let nearest = store
        .find_nearest_float(&probe, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float table scan after reopen");
    let farthest = store
        .find_farthest_float(&probe, MODEL, 10, FloatMetric::Cosine)
        .expect("find_farthest_float table scan after reopen");

    let mut problems = serving_set_problems("find_nearest_float (table scan)", &nearest);
    problems.extend(serving_set_problems(
        "find_farthest_float (table scan)",
        &farthest,
    ));
    assert!(
        problems.is_empty(),
        "FLOAT TABLE SCAN REGRESSION: the table scan reported a fixed generation 0 \
         instead of the serving generation it filtered on.\n  {}",
        problems.join("\n  ")
    );
}
