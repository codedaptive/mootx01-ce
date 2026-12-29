// codechi:test rit
//! Container batch writes: equal to single calls, refused when the generation is
//! retired elsewhere.

use super::*;

#[test]
fn batch_matches_single_calls() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let store = VectorStore::open(storage).unwrap();
    let generation = store.serving_generation("span-m").unwrap();
    let upsert = |node: &str, revision: &str, values: Vec<f32>| ContainerVectorWrite::Upsert { node_id: node.into(),
        span_model_id: "span-m".into(), span_generation: generation, revision: revision.into(), model_version: "1".into(), coefficients: values };
    store.write_container_vectors(&[upsert("a", "r1", vec![1.0, 0.0]), upsert("b", "r1", vec![1.0, 0.0])], 1).unwrap();
    assert_eq!(found(&store, generation, &[("a", "r1"), ("b", "r1")]), BTreeSet::from(["a".to_string(), "b".to_string()]));

    // Republish a under r2 and retire r1 in one batch.
    store.write_container_vectors(&[upsert("a", "r2", vec![1.0, 0.0]), ContainerVectorWrite::Delete { node_id: "a".into(),
        span_model_id: "span-m".into(), span_generation: generation, revision: "r1".into() }], 1).unwrap();
    assert_eq!(found(&store, generation, &[("a", "r2")]), BTreeSet::from(["a".to_string()]));
    assert!(found(&store, generation, &[("a", "r1")]).is_empty());

    // A non-finite upsert anywhere in the batch: nothing lands.
    assert!(matches!(store.write_container_vectors(&[upsert("c", "r1", vec![1.0, 0.0]), upsert("d", "r1", vec![f32::NAN, 0.0])], 1),
        Err(SynapseKitError::NonFiniteVector(_))));
    assert!(found(&store, generation, &[("c", "r1")]).is_empty());
    // A span generation that is not the serving one: nothing lands.
    let stale = ContainerVectorWrite::Upsert { node_id: "e".into(), span_model_id: "span-m".into(), span_generation: generation + 1,
        revision: "r1".into(), model_version: "1".into(), coefficients: vec![1.0, 0.0] };
    assert!(matches!(store.write_container_vectors(&[stale, upsert("f", "r1", vec![1.0, 0.0])], 1),
        Err(SynapseKitError::InvalidPayload(ref m)) if m == "span generation changed"));
    assert!(found(&store, generation, &[("f", "r1")]).is_empty());
    store.write_container_vectors(&[], 1).unwrap();
}

/// The writer's cached serving generation is stale: another store on the same
/// storage published the span model's next generation. The batch's generation
/// check reads the registry inside the transaction, so the refusal rolls every
/// row back.
#[test]
fn batch_refused_when_generation_retired_elsewhere() {
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::{Column, TypedValue};
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let writer = VectorStore::open(storage.clone()).unwrap();
    let publisher = VectorStore::open(storage.clone()).unwrap();
    let generation = writer.serving_generation("span-m").unwrap();
    publisher.begin_shadow_generation(&["span-m"]).unwrap();
    publisher.publish_shadow_generation(&["span-m"]).unwrap();
    assert_eq!(publisher.serving_generation("span-m").unwrap(), generation + 1);

    let write = ContainerVectorWrite::Upsert { node_id: "a".into(), span_model_id: "span-m".into(),
        span_generation: generation, revision: "r1".into(), model_version: "1".into(), coefficients: vec![1.0, 0.0] };
    let refused = writer.write_container_vectors(&[write], 1);
    assert!(matches!(refused, Err(SynapseKitError::InvalidPayload(ref m)) if m == "span generation changed"),
        "a retired span generation is refused as a generation change; got {refused:?}");
    let rows = storage.row_store().count("vectors", Some(&StoragePredicate::Eq(Column::new("vectors", "model_id"),
        TypedValue::Text(VectorStore::container_model_id("span-m", generation, "r1"))))).unwrap();
    assert_eq!(rows, 0, "a refused batch leaves no row behind");
}
