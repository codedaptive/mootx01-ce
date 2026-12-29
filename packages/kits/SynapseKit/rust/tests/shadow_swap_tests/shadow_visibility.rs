// codechi:test zit
//! Shadow rows stay invisible to reads before publish; peak shadow storage is measured.

use super::*;

// ── shadow rows invisible before publish ──────────────────────────────

/// vectors written while a shadow is active do NOT appear in any read
/// path until `publish_shadow_generation` commits the flip.
///
/// Falsification: removing the serving-gen filter from `fetch_float_records`
/// causes shadow-tagged rows to surface in find_nearest_float before publish,
/// flipping this gate red.
#[test]
fn shadow_rows_invisible_before_publish() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);

    // Write N serving-generation vectors.
    insert_float_vectors(&store, HNSW_THRESHOLD as usize + 2, 10);

    // Capture a reference result set from the serving generation.
    let probe: Vec<f32> = (0..4).map(|i| i as f32 * 0.1).collect();
    let results_before: Vec<String> = store
        .find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine)
        .expect("find before shadow")
        .into_iter()
        .map(|m| m.item_id)
        .collect();
    assert!(!results_before.is_empty(), "serving results must be non-empty");

    // Begin a shadow and write new vectors tagged with shadow generation.
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");

    let shadow_items = ["shadow-only-X", "shadow-only-Y"];
    for id in &shadow_items {
        let floats: Vec<f32> = vec![0.9, 0.1, 0.1, 0.1];
        store
            .add_payload(id, 0, &VectorPayload::from_f32(&floats), MODEL_A, "v2", FILED_AT + 1)
            .expect("shadow add_payload");
    }

    // GATE: find_nearest_float must return the same serving items as before
    // the shadow was opened. Shadow-only items must NOT appear.
    let results_during: Vec<String> = store
        .find_nearest_float(&probe, MODEL_A, 5, FloatMetric::Cosine)
        .expect("find during shadow")
        .into_iter()
        .map(|m| m.item_id)
        .collect();
    for shadow_id in &shadow_items {
        assert!(
            !results_during.contains(&shadow_id.to_string()),
            "shadow item {shadow_id} must be invisible before publish, \
             found in results: {results_during:?}"
        );
    }
    // Serving items must still appear.
    for id in &results_before {
        assert!(
            results_during.contains(id),
            "serving item {id} disappeared during shadow build"
        );
    }
}

// ── shadow-only items invisible to keyword and recent-item paths ─────

/// shadow-only items (written during an active shadow but before
/// publish) must not surface in `find_by_keyword` or `recent_item_ids`.
///
/// Falsification: removing the serving-gen filter from find_by_keyword or
/// recent_item_ids causes shadow-only items to surface before publish.
#[test]
fn shadow_only_items_invisible_to_keyword_and_recent() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);

    // Write a binary serving vector so recent_item_ids has serving rows.
    use engram_lib::Engram;
    let e = Engram::new(0xABCD1234ABCD1234, 0xDEADBEEFDEADBEEF, 0x1234567812345678, 0x9876543298765432);
    let binary_payload = VectorPayload::from_engram(&e);
    store
        .add_payload("serving-bin-item", 0, &binary_payload, "bin-model", "v1", FILED_AT)
        .expect("serving binary add");

    // Begin shadow for MODEL_A and write a float shadow item.
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    let shadow_float_item = "shadow-float-unique-99";
    store
        .add_payload(shadow_float_item, 0,
            &VectorPayload::from_f32(&[0.5, 0.5, 0.5, 0.5]),
            MODEL_A, "v2", FILED_AT + 100)
        .expect("shadow float add");

    // find_by_keyword: shadow item must not appear.
    let keyword_hits = store
        .find_by_keyword("shadow-float-unique", 10)
        .expect("find_by_keyword");
    let keyword_ids: Vec<&str> = keyword_hits.iter().map(|s| s.as_str()).collect();
    assert!(
        !keyword_ids.contains(&shadow_float_item),
        "shadow item {shadow_float_item} surfaced in find_by_keyword: {keyword_ids:?}"
    );

    // recent_item_ids: shadow item must not appear.
    let recent = store.recent_item_ids(10).expect("recent_item_ids");
    assert!(
        !recent.contains(&shadow_float_item.to_string()),
        "shadow item {shadow_float_item} surfaced in recent_item_ids: {recent:?}"
    );
}

// ── measured storage peak ────────────────────────────────────────────

/// peak_shadow_storage_bytes returns a positive value after shadow
/// writes, reflecting measured payload bytes accumulated during the shadow build.
#[test]
fn measured_storage_peak() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);

    // Write serving vectors.
    insert_float_vectors(&store, 3, 100);

    // Begin shadow and write shadow vectors (single add_payload).
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    let floats = vec![0.1_f32, 0.2, 0.3, 0.4];
    let shadow_payload = VectorPayload::from_f32(&floats);
    let shadow_bytes_len = shadow_payload.bytes.len() as i64;
    store
        .add_payload("peak-shadow-item", 0, &shadow_payload, MODEL_A, "v2", FILED_AT + 1)
        .expect("shadow add_payload");

    // Gate: peak bytes > 0 and at least as large as the payload we wrote.
    let peak = store.peak_shadow_storage_bytes(MODEL_A);
    assert!(
        peak >= shadow_bytes_len,
        "peak_shadow_storage_bytes must be >= {shadow_bytes_len}, got {peak}"
    );
}
