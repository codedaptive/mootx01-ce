// codechi:test zut
use super::*;
use persistence_kit::inmemory::InMemoryStorage;

fn counted_memory_storage() -> (Arc<dyn Storage>, Arc<ReadCounters>) {
    let counters = Arc::new(ReadCounters::default());
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    (Arc::new(CountingStorage { inner, counters: Arc::clone(&counters) }), counters)
}

#[test]
fn trained_chunk_count_reads_the_meta_row_alone() {
    let (storage, counters) = counted_memory_storage();
    storage.migrate(&BasisStore::schema_declaration()).unwrap();
    let key_and_metadata = |model: &str, trained: i64| -> BTreeMap<String, TypedValue> {
        BTreeMap::from([
            ("model_id".into(), TypedValue::Text(model.into())),
            ("model_version".into(), TypedValue::Text("1".into())),
            ("trained_at".into(), TypedValue::Timestamp(1_750_000_000_000)),
            ("trained_chunk_count".into(), TypedValue::Int(trained)),
        ])
    };
    for model in ["both", "part-only"] {
        let mut part = key_and_metadata(model, 99);
        part.insert("part_index".into(), TypedValue::Int(0));
        part.insert("basis".into(), TypedValue::Blob(vec![1, 2, 3]));
        storage.row_store().insert("corpus_provider_basis", part).unwrap();
    }
    storage.row_store().insert("corpus_provider_basis_meta", key_and_metadata("both", 7)).unwrap();

    let store = BasisStore::new(Arc::clone(&storage));
    for (model, version, expected) in [
        ("both", "1", Some(7)), ("both", "2", None), ("part-only", "1", None), ("absent", "1", None),
    ] {
        assert_eq!(store.trained_chunk_count(model, version).unwrap(), expected, "{model} {version}");
    }
    assert_eq!(counters.basis_reads.load(Ordering::SeqCst), 0);
}

#[test]
fn settle_count_read_touches_no_basis_row() {
    let (storage, counters) = counted_memory_storage();
    let source = MapSource::new();
    seed(&source, 3);
    let engine = make_engine(Arc::clone(&storage), source);
    engine.reindex(NOW_MILLIS).unwrap();

    counters.reset();
    assert!(engine.index_content("owed-000", NOW_MILLIS + 1).unwrap());
    assert!(counters.basis_meta_reads.load(Ordering::SeqCst) > 0, "the settle read the trained count");
    assert_eq!(counters.basis_reads.load(Ordering::SeqCst), 0);
}
