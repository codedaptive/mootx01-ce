// codechi:test rit
//! Reclaim resumes after a crash and keeps a shadow begun during it.

use super::*;

// ── crash mid-reclaim — TRUE resumability test ───────────────────────

/// True resumability using `batch_limit`.
///
/// A `batch_limit` capped below the superseded-row count manufactures a
/// partial-reclaim state. A store drop+reopen simulates a mid-reclaim kill.
/// The second pass (unbounded) must delete the REMAINDER (`count2 > 0`).
/// A third pass asserts idempotency (0 deletions).
///
/// Discriminated by:
///   - removing the batch-limit SELECT+IN pattern → DELETE removes all rows
///     on the first pass → count2 == 0 (not > 0) → gate FAILS
///   - de-transactionalizing the flip → doesn't affect this gate (flip is
///     already committed before reclaim; the gate owns the reclaim path)
#[test]
fn crash_mid_reclaim_resumability() {
    let (_scratch, db) = tmp_db();

    // Corpus large enough that batch_limit=3 is below the superseded count.
    let corpus = HNSW_THRESHOLD as usize + 5;  // 10 rows when HNSW_THRESHOLD=5

    // Phase A: populate serving, shadow-swap, publish.
    {
        let store = open_store(&db);
        insert_float_vectors(&store, corpus, 40);
        store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        insert_float_vectors_prefixed(&store, corpus, 41, "new");
        store.publish_shadow_generation(&[MODEL_A]).expect("publish");
        // After publish: `corpus` superseded rows (serving_gen was 0, now 1).

        // First pass: batch_limit=3 < corpus=10 → leaves rows and registry intact.
        let batch_cap: usize = 3;
        let summary1 = store
            .reclaim_superseded_generations(Some(batch_cap))
            .expect("reclaim pass 1 (capped)");
        let count1: usize = summary1.values().sum();
        assert_eq!(count1, batch_cap,
            "first capped pass must delete exactly batch_limit={batch_cap} rows; got {count1}");

        // Superseded rows must remain (bounded pass is not complete).
        // Store dropped here to simulate mid-reclaim kill.
    }

    // Phase B: reopen — simulates process restart after mid-reclaim kill.
    {
        let store_b = open_store(&db);

        // Queries on reopen must still return correct results (new-gen items).
        let probe: Vec<f32> = vec![0.2, 0.3, 0.1, 0.4];
        let results_on_reopen: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, corpus, FloatMetric::Cosine)
            .expect("find after kill+reopen")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_on_reopen.is_empty(),
            "must return results after kill+reopen");
        for id in &results_on_reopen {
            assert!(id.starts_with("new-"),
                "post-reopen results must be new-gen items, got '{id}'");
        }

        // Second pass: unbounded → deletes the remaining superseded rows.
        let summary2 = store_b
            .reclaim_superseded_generations(None)
            .expect("reclaim pass 2 (unbounded)");
        let count2: usize = summary2.values().sum();
        assert!(count2 > 0,
            "second unbounded pass must delete remaining superseded rows (count2 > 0); got {count2}");

        // Zero superseded rows must survive after the second pass.
        // Verify by running a third pass — must delete 0 rows.
        let summary3 = store_b
            .reclaim_superseded_generations(None)
            .expect("reclaim pass 3 (idempotency)");
        let count3: usize = summary3.values().sum();
        assert_eq!(count3, 0,
            "idempotency: third pass must delete 0 rows; got {count3}");

        // Queries must remain correct after the complete reclaim.
        let results_after = store_b
            .find_nearest_float(&probe, MODEL_A, corpus, FloatMetric::Cosine)
            .expect("find after second unbounded pass");
        assert!(!results_after.is_empty(),
            "results must be non-empty after complete reclaim");
        for m in &results_after {
            assert!(m.item_id.starts_with("new-"),
                "post-reclaim results must all be new-gen, got '{}'", m.item_id);
        }
    }
}

/// Reclaim lists the registry, then works through the models. A begin that
/// lands after the listing must keep its shadow: the rows written into it
/// survive, and the registry still records it as building.
#[test]
fn reclaim_keeps_shadow_begun_during_it() {
    let (_scratch, db) = tmp_db();
    let (storage, _armed) = open_fault_storage(&db);
    let store = Arc::new(VectorStore::open_with_hnsw_threshold(storage.clone() as Arc<dyn Storage>, HNSW_THRESHOLD)
        .expect("open store"));
    insert_float_vectors_prefixed(&store, 4, 180, "gen0");
    store.begin_shadow_generation(&[MODEL_A]).expect("begin");
    insert_float_vectors_prefixed(&store, 4, 181, "gen1");
    store.publish_shadow_generation(&[MODEL_A]).expect("publish");

    {
        let weak = Arc::downgrade(&store);
        *storage.fault_row_store.hooks.after_registry_scan.lock().unwrap() = Some(Box::new(move || {
            let store = weak.upgrade().expect("store alive during reclaim");
            store.begin_shadow_generation(&[MODEL_A]).expect("begin during reclaim");
            store.add_payload("late", 0, &VectorPayload::from_f32(&[0.1, 0.2, 0.3, 0.4]), MODEL_A, "v1", FILED_AT)
                .expect("write into the new shadow");
        }));
    }
    store.reclaim_superseded_generations(None).expect("reclaim");

    let building = store.building_shadow_generations().unwrap();
    assert_eq!(building.get(MODEL_A).copied(), Some(2), "the begun shadow is still building");
    let rows_at = |generation: i64| storage.row_store().count("vectors", Some(&StoragePredicate::all(vec![
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "model_id"), TypedValue::Text(MODEL_A.into())),
        StoragePredicate::Eq(persistence_kit::Column::new("vectors", "generation"), TypedValue::Int(generation)),
    ]))).unwrap();
    assert_eq!(rows_at(2), 1, "the row written into the new shadow survives reclaim");
    assert_eq!(rows_at(1), 4, "serving rows survive");
    assert_eq!(rows_at(0), 0, "superseded rows are reclaimed");
}
