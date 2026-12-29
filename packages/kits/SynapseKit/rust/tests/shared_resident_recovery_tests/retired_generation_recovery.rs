// codechi:test rit
//! Recovery after a generation retires: the delete notifications of a retired
//! generation keep the serving lanes.

use super::*;
use crate::exact_key_fixtures::{raw_row, text};

/// A delete notification for a row of a generation that no longer serves leaves the serving
/// model's resident lanes in place (twin of Swift `retiredGenerationDeleteKeepsServingLanes`).
/// After a publish to generation 1, reclaiming the retired generation-0 rows emits one delete
/// per row. Each resolves through the commit-address inventory to generation 0, so applying
/// them drops neither the float index nor the HNSW graph, and the next float query is served by
/// the generation-1 graph with no rebuild.
#[test]
fn retired_generation_delete_keeps_serving_lanes() {
    let scratch = scratch_dir();
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.path().join("estate.sqlite").to_string_lossy().to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    cfg.residency_hint = ResidencyHint::RamResident;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"));
    let store = VectorStore::open_with_hnsw_threshold(storage, 4).expect("open store");
    let rows = |prefix: &str, offset: f32| -> Vec<VectorPayloadInput> {
        (0..COMMITTED)
            .map(|i| {
                let step = i as f32;
                float_input(MODEL, &format!("{prefix}-{i}"), &[1.0, 0.1 * step + offset, 0.05 * step, 0.5])
            })
            .collect()
    };
    store.add_payloads(&rows("old", 0.0)).expect("generation-0 rows");
    let shadow = store.begin_shadow_generation(&[MODEL]).expect("begin shadow")[MODEL];
    assert_eq!(shadow, 1, "setup: the shadow is generation 1");
    store.add_payloads(&rows("new", 0.3)).expect("generation-1 rows");
    store.publish_shadow_generation(&[MODEL]).expect("publish generation 1");
    // Subscribes the commit stream, with its address inventory, before the reclaim commits.
    store.publish_resident_index().expect("subscribe the commit stream");

    let probe = [1.0_f32, 0.0, 0.0, 0.0];
    store.find_nearest_float(&probe, MODEL, 3, FloatMetric::Cosine).expect("serving query");
    assert!(store.float_index_resident(MODEL), "setup: the float index is resident");
    assert!(store.hnsw_index_resident(MODEL), "setup: the generation-1 graph is resident");
    assert_eq!(store.last_served_graph_generation(MODEL), Some(1), "setup: generation 1 serves");
    let builds = store.hnsw_build_count_for(MODEL);

    let reclaimed = store.reclaim_superseded_generations(None).expect("reclaim generation 0");
    assert_eq!(reclaimed.get(MODEL).copied(), Some(COMMITTED), "setup: every generation-0 row is deleted");
    // A foreground drain applies every delete notification without a float query, which would
    // rebuild a dropped float index and reload the persisted graph.
    store.publish_resident_index().expect("apply the delete notifications");

    assert!(store.float_index_resident(MODEL), "a retired-generation delete must keep the float index");
    assert!(store.hnsw_index_resident(MODEL), "a retired-generation delete must keep the graph");
    let hits = store
        .find_nearest_float(&probe, MODEL, COMMITTED, FloatMetric::Cosine)
        .expect("serving query");
    assert!(hits.iter().all(|hit| hit.item_id.starts_with("new-")), "only generation-1 rows may be served");
    assert_eq!(store.last_served_graph_generation(MODEL), Some(1), "the generation-1 graph must serve");
    assert!(store.hnsw_index_resident(MODEL), "the graph must stay resident after the query");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds, "the kept graph must not be rebuilt");
}

#[test]
fn delete_after_first_observer_start_keeps_serving_lanes() {
    const DELETED_MODEL: &str = "deleted-model";
    let probe = [1.0_f32, 0.0, 0.0, 0.0];
    let storage = inner_storage();
    open_schema(&storage);
    let rows = storage.row_store();
    raw_row(rows.as_ref(), &[
        ("item_id", text("served")),
        ("model_id", text(MODEL)),
        ("kind", TypedValue::Int(VectorKind::Float32.raw())),
        ("dim", TypedValue::Int(4)),
        ("payload", TypedValue::Blob(VectorPayload::from_f32(&probe).bytes)),
    ], &[]);
    raw_row(rows.as_ref(), &[("item_id", text("deleted")), ("model_id", text(DELETED_MODEL))], &[]);
    let store = VectorStore::open(storage.clone()).expect("open store");

    stage_in_transaction(&storage, &store, &[input("staged-model", "staged", 0)], true);
    store.find_nearest_float(&probe, MODEL, 3, FloatMetric::Cosine).expect("serving query");
    assert!(store.float_index_resident(MODEL), "setup: the float index is resident");

    store.delete_vector("deleted", DELETED_MODEL).expect("delete the other model's row");
    let items: Vec<String> = rows_in(&storage, VECTORS, VECTOR_ORDER).iter().map(|row| text_of(row, "item_id")).collect();
    assert_eq!(items, ["served", "staged"], "setup: only the other model's row is deleted");
    store.publish_resident_index().expect("apply the delete notification");

    assert!(store.float_index_resident(MODEL), "another model's delete must keep the float index");
    let hits = store.find_nearest_float(&probe, MODEL, 3, FloatMetric::Cosine).expect("serving query");
    let served: Vec<&str> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
    assert_eq!(served, ["served"], "the kept lane serves the model's row");
}
