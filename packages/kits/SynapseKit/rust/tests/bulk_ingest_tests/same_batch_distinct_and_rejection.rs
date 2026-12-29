// codechi:test rit
//! Distinct index and model in one batch both survive; a shadowed invalid float
//! duplicate rejects the whole batch.

use super::*;

/// Control: `vector_index` and `model_id` each name a different logical
/// position, so records that differ only in those fields must both survive,
/// even in one batch. Checked in a memory-only store and in a sidecar-backed
/// store.
#[test]
fn same_batch_distinct_index_and_model_both_survive() {
    let batch = [
        position_input("versioned", 0, "test-model", "1", Engram::new(0, 0, 0, 0)),
        position_input("versioned", 1, "test-model", "1", Engram::new(7, 0, 0, 0)),
        position_input("versioned", 0, "other-model", "1", Engram::new(7, 0, 0, 0)),
    ];

    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let memory_only = VectorStore::new_no_sidecar(storage);
    // Build the empty resident index before upsert can mask batch dedup defects.
    assert!(memory_only.find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 1)
        .expect("initialize empty memory-only index").is_empty());
    assert_eq!(memory_only.resident_snapshot_for_testing().count, 0);
    memory_only.add_payloads(&batch).expect("memory-only batch");
    let snap = memory_only.resident_snapshot_for_testing();
    let mut slots: Vec<_> = (0..snap.count)
        .filter(|&i| !snap.is_tombstoned(i))
        .map(|i| (snap.keys[i].vector_index, snap.keys[i].model_id.as_str()))
        .collect();
    slots.sort();
    assert_eq!(slots, vec![(0, "other-model"), (0, "test-model"), (1, "test-model")]);
    assert_distinct_positions_survive(&memory_only);

    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let sidecar = VectorStore::new(storage, Some(side.clone()));
    assert!(sidecar.find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 1)
        .expect("initialize empty sidecar index").is_empty());
    assert_eq!(sidecar.resident_snapshot_for_testing().count, 0);
    sidecar.add_payloads(&batch).expect("sidecar batch");
    let snap = sidecar.resident_snapshot_for_testing();
    let mut slots: Vec<_> = (0..snap.count)
        .filter(|&i| !snap.is_tombstoned(i))
        .map(|i| (snap.keys[i].vector_index, snap.keys[i].model_id.as_str()))
        .collect();
    slots.sort();
    assert_eq!(slots, vec![(0, "other-model"), (0, "test-model"), (1, "test-model")]);
    assert_distinct_positions_survive(&sidecar);
    assert_sidecar_live_count(&side, 3);
}

/// Control: finite validation covers every row before the first write (SPEC
/// B-13g). The batch holds a NaN float row, then a finite float row at the same
/// logical position, then a valid binary row. The later finite duplicate must not
/// hide the earlier invalid row, so the whole batch is refused and nothing is written.
#[test]
fn shadowed_invalid_float_duplicate_rejects_whole_batch() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    let float_at_index_one = |values: [f32; 8]| VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 1,
        payload: VectorPayload::from_f32(&values),
        model_id: "test-model".to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    };
    let mut with_nan = [0.5f32; 8];
    with_nan[0] = f32::NAN;
    let batch = vec![
        float_at_index_one(with_nan),
        float_at_index_one([1.0f32; 8]),
        versioned_v1(),
    ];

    let err = store
        .add_payloads(&batch)
        .expect_err("a batch holding a NaN row must be refused");
    assert!(
        matches!(err, SynapseKitError::NonFiniteVector(_)),
        "expected NonFiniteVector, got {err:?}"
    );
    assert!(
        live_versioned_slots(&store).is_empty(),
        "no binary slot may be written by a refused batch"
    );
    let float_hits = store
        .find_nearest_float(&[1.0f32; 8], "test-model", 5, FloatMetric::Cosine)
        .expect("float find");
    assert!(
        float_hits.is_empty(),
        "no float row may be written by a refused batch; got {float_hits:?}"
    );
}
