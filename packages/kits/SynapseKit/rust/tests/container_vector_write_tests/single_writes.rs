// codechi:test rit
//! Single container writes refused when the generation changes or is retired.

use super::*;

#[test]
fn single_call_refused_when_generation_changes_during_call() {
    let underlying: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let flip = Arc::new(GenerationFlip { generation: AtomicI64::new(-1), fired: AtomicBool::new(false) });
    let storage: Arc<dyn Storage> = Arc::new(FlipStorage { inner: underlying.clone(), flip: flip.clone() });
    let store = VectorStore::open(storage).unwrap();
    store.begin_shadow_generation(&["span-m"]).unwrap();
    store.publish_shadow_generation(&["span-m"]).unwrap();
    let generation = store.serving_generation("span-m").unwrap();
    flip.generation.store(generation, Ordering::SeqCst);

    let refused = store.upsert_container_vector("a", "span-m", generation, "r1", "1", &[1.0, 0.0], 1);
    assert!(flip.fired.load(Ordering::SeqCst), "the generation flip must occur during the upsert");
    assert!(matches!(refused, Err(SynapseKitError::InvalidPayload(ref m)) if m == "span generation changed"),
        "a generation changed during the call must be refused; got {refused:?}");
    let rows = underlying.row_store().count("vectors", Some(&StoragePredicate::Eq(Column::new("vectors", "model_id"),
        TypedValue::Text(VectorStore::container_model_id("span-m", generation, "r1"))))).unwrap();
    assert_eq!(rows, 0, "a refused single upsert leaves no row behind");
}

#[test]
fn single_call_refused_when_generation_retired_elsewhere() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let writer = VectorStore::open(storage.clone()).unwrap();
    let publisher = VectorStore::open(storage.clone()).unwrap();
    let generation = writer.serving_generation("span-m").unwrap();
    publisher.begin_shadow_generation(&["span-m"]).unwrap();
    publisher.publish_shadow_generation(&["span-m"]).unwrap();
    assert_eq!(publisher.serving_generation("span-m").unwrap(), generation + 1);

    let refused = writer.upsert_container_vector("a", "span-m", generation, "r1", "1", &[1.0, 0.0], 1);
    assert!(matches!(refused, Err(SynapseKitError::InvalidPayload(ref m)) if m == "span generation changed"),
        "a retired span generation is refused as a generation change; got {refused:?}");
    let rows = storage.row_store().count("vectors", Some(&StoragePredicate::Eq(Column::new("vectors", "model_id"),
        TypedValue::Text(VectorStore::container_model_id("span-m", generation, "r1"))))).unwrap();
    assert_eq!(rows, 0, "a refused single upsert leaves no row behind");
}
