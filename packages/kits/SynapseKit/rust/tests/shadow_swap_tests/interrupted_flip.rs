// codechi:test rit
//! An interrupted flip rolls back.

use super::*;

/// Fault-injection mid-flip atomicity.
///
/// A `FaultRowStore` injects an error on the SECOND `upsert` to
/// `vector_generations` inside `publish_shadow_generation`'s transaction.
/// For a two-model flip this fires after MODEL_A's row is written but before
/// MODEL_B's row commits. The transaction rolls back.
///
/// After the failed publish, a clean-storage reopen must show BOTH models
/// still serving the old generation (all-or-nothing rollback).
///
/// **Falsification**: de-transactionalizing the flip (one `COMMIT` per model
/// row instead of one wrapping `COMMIT`) means MODEL_A's row commits before
/// the fault fires. On reopen, MODEL_A serves new-gen items and MODEL_B
/// serves old-gen items. The all-old-gen assertion on MODEL_A fails,
/// proving the transaction was removed.
#[test]
fn interrupted_flip() {
    const MODEL_B: &str = "shadow-model-b-fault";
    let (_scratch, db) = tmp_db();
    let n = HNSW_THRESHOLD as usize + 2;

    // Phase A: build shadows for MODEL_A and MODEL_B on the fault-injected store.
    {
        let sqlite_storage = Arc::new(
            SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite {
                    path: db.clone(),
                    busy_timeout_secs: 5.0,
                },
            )).expect("open SqliteStorage for FaultStorage"),
        );
        let armed = Arc::new(AtomicBool::new(false));
        let fault_storage = Arc::new(FaultStorage::new(sqlite_storage, armed.clone()));

        let store = VectorStore::open_with_hnsw_threshold(
            fault_storage as Arc<dyn Storage>,
            HNSW_THRESHOLD,
        ).expect("open VectorStore on FaultStorage");

        // Write old-gen serving rows for MODEL_A ('item-' prefix from helper).
        insert_float_vectors(&store, n, 70);

        // Write old-gen serving rows for MODEL_B ('base-b-' prefix).
        let mut rng_b = SplitMix64SW::new(71);
        for i in 0..n {
            let floats: Vec<f32> = (0..4).map(|_| rng_b.next_f32() * 2.0 - 1.0).collect();
            store
                .add_payload(&format!("base-b-{i}"), 0, &VectorPayload::from_f32(&floats),
                    MODEL_B, "v1", FILED_AT)
                .expect("MODEL_B serving add");
        }

        // Begin shadow for BOTH models simultaneously.
        store.begin_shadow_generation(&[MODEL_A, MODEL_B]).expect("begin shadow both");

        // Write new-gen shadow rows for MODEL_A ('new-a-' prefix).
        insert_float_vectors_prefixed(&store, n, 72, "new-a");

        // Write new-gen shadow rows for MODEL_B ('new-b-' prefix).
        let mut rng_b2 = SplitMix64SW::new(73);
        for i in 0..n {
            let floats: Vec<f32> = (0..4).map(|_| rng_b2.next_f32() * 2.0 - 1.0).collect();
            store
                .add_payload(&format!("new-b-{i}"), 0, &VectorPayload::from_f32(&floats),
                    MODEL_B, "v1", FILED_AT + 1)
                .expect("MODEL_B shadow add");
        }

        // Arm the fault injector: the second upsert to vector_generations (MODEL_B's
        // registry row) will return an error, rolling back the entire flip transaction.
        armed.store(true, Ordering::Release);

        let result = store.publish_shadow_generation(&[MODEL_A, MODEL_B]);
        assert!(result.is_err(),
            "interrupted_flip: publish_shadow_generation must fail when mid-flip fault fires");

        // Fault-injected store dropped here — simulates crash/close after failed flip.
    }

    // Phase B: reopen on the CLEAN storage path (no fault injection).
    // Both models must still serve old-gen items — the rolled-back transaction
    // left the registry unchanged.
    {
        let store_b = open_store(&db);
        let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];

        // MODEL_A: must serve old-gen 'item-' rows, NOT 'new-a-' shadow rows.
        let results_a: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, n, FloatMetric::Cosine)
            .expect("find MODEL_A after interrupted flip")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_a.is_empty(),
            "interrupted_flip: MODEL_A must have results after rolled-back flip");
        for id in &results_a {
            assert!(id.starts_with("item-"),
                "interrupted_flip: MODEL_A result '{id}' must be old-gen \
                 (prefix 'item-') after all-or-nothing rollback");
        }

        // MODEL_B: must serve old-gen 'base-b-' rows, NOT 'new-b-' shadow rows.
        let results_b: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_B, n, FloatMetric::Cosine)
            .expect("find MODEL_B after interrupted flip")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_b.is_empty(),
            "interrupted_flip: MODEL_B must have results after rolled-back flip");
        for id in &results_b {
            assert!(id.starts_with("base-b-"),
                "interrupted_flip: MODEL_B result '{id}' must be old-gen \
                 (prefix 'base-b-') after all-or-nothing rollback");
        }
    }
}
