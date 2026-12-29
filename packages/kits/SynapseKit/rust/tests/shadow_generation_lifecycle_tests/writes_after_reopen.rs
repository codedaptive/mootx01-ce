// codechi:test zit
//! Writes after a cold reopen land at the serving generation.

use super::*;

// ── add_payload after reopen writes at the serving generation ────────────────
//
// The write must be tagged with the registry's serving generation (1), so the
// row is visible to queries after the reopen. Tagging it with the generic
// fallback 0 would store the row at a generation the store does not serve.
#[test]
fn add_payload_after_reopen_lands_at_serving_generation() {
    const MODEL: &str = "float-reopen-add-payload";
    const LATE: &str = "late-0";
    const LATE_VEC: [f32; 4] = [0.0, 0.6, 0.8, 0.0];
    let (_scratch, path) = tmp_db();
    seed_then_publish(&path, MODEL);

    let (store, storage) = open_store_with_storage(&path);
    // The first write after the reopen, before any read on this store.
    add_float(&store, LATE, &LATE_VEC, MODEL, "v2");

    // Probe with the row's own vector so a visible late-0 ranks first.
    let results = store
        .find_nearest_float(&LATE_VEC, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float after late write");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
    let served = served_generation(&results, LATE);
    let raw = raw_generations_for_item(&storage, MODEL, LATE);

    let mut problems = Vec::new();
    if served != Some(1) {
        problems.push(format!(
            "find_nearest_float: late-0 must be returned with generation 1. \
             served={served:?} ids={ids:?}"
        ));
    }
    if raw != vec![1] {
        problems.push(format!(
            "vectors table: the late-0 row must be written at generation 1. \
             raw generations={raw:?}"
        ));
    }
    assert!(
        problems.is_empty(),
        "FLOAT WRITE ROUTING REGRESSION: add_payload after a cold reopen wrote to the \
         empty serving-generation cache default (0) instead of the registry's serving \
         generation (1).\n  {}",
        problems.join("\n  ")
    );
}

// ── add_payloads batch after reopen writes at the serving generation ─────────
//
// Same contract as the single-row write, through the batch path.
#[test]
fn add_payloads_batch_after_reopen_lands_at_serving_generation() {
    const MODEL: &str = "float-reopen-add-payloads";
    const LATE_A: &str = "late-a";
    const LATE_B: &str = "late-b";
    const LATE_A_VEC: [f32; 4] = [0.6, 0.0, 0.0, 0.8];
    const LATE_B_VEC: [f32; 4] = [0.0, 0.8, 0.0, 0.6];
    let (_scratch, path) = tmp_db();
    seed_then_publish(&path, MODEL);

    let (store, storage) = open_store_with_storage(&path);
    store
        .add_payloads(&[
            float_input(LATE_A, &LATE_A_VEC, MODEL, "v2"),
            float_input(LATE_B, &LATE_B_VEC, MODEL, "v2"),
        ])
        .expect("add_payloads after reopen");

    let results = store
        .find_nearest_float(&LATE_A_VEC, MODEL, 10, FloatMetric::Cosine)
        .expect("find_nearest_float after batch write");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    let mut problems = Vec::new();
    for item in [LATE_A, LATE_B] {
        let served = served_generation(&results, item);
        if served != Some(1) {
            problems.push(format!(
                "find_nearest_float: {item} must be returned with generation 1. \
                 served={served:?} ids={ids:?}"
            ));
        }
        let raw = raw_generations_for_item(&storage, MODEL, item);
        if raw != vec![1] {
            problems.push(format!(
                "vectors table: the {item} row must be written at generation 1. \
                 raw generations={raw:?}"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "FLOAT BATCH WRITE ROUTING REGRESSION: add_payloads after a cold reopen wrote \
         to the empty serving-generation cache default (0) instead of the registry's \
         serving generation (1).\n  {}",
        problems.join("\n  ")
    );
}
