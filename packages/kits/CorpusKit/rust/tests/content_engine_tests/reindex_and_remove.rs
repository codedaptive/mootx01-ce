// codechi:test rit
use super::*;

#[test]
fn whole_content_reindex_uses_bounded_parallel_embedding_preparation() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    for index in 0..12 {
        source
            .put(
                &format!("parallel reindex content {index}"),
                &format!("parallel-{index}"),
                NOW,
            )
            .expect("put content");
    }
    let probe = Arc::new(ReindexConcurrencyProbe::default());
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .expect("configuration"),
        source as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Pretrained {
            provider: Box::new(ReindexConcurrencyProvider {
                probe: Arc::clone(&probe),
            }),
        }],
    )
    .expect("engine");

    engine.reindex(NOW).expect("reindex");

    let bound = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1);
    let peak = probe.peak.load(Ordering::SeqCst);
    assert!(peak <= bound, "peak {peak} exceeded worker bound {bound}");
    if bound > 1 {
        assert!(peak > 1, "parallel-capable host ran reindex serially");
    }
    assert_eq!(engine.indexed_content_ids().expect("indexed IDs").len(), 12);
}

#[test]
fn remove_clears_derived_state_and_records_cursor() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    let rec = store.put("Removable content.", "drawer-r", NOW).unwrap();
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "drawer-r".into(),
                revision: rec.revision,
                digest: rec.digest.clone(),
            },
            Some("1"),
            NOW,
        )
        .unwrap();
    store.remove("drawer-r", NOW).unwrap();
    engine
        .apply_change(
            &CorpusContentChange::Remove {
                id: "drawer-r".into(),
                revision: rec.revision,
            },
            Some("2"),
            NOW,
        )
        .unwrap();

    assert!(item_ids(&storage, "vectors", "item_id").is_empty());
    assert!(engine.indexed_content_ids().unwrap().is_empty());
    assert_eq!(engine.applied_feed_cursor().unwrap(), Some("2".to_string()));
    assert!(engine.recall("removable content", 10).unwrap().is_empty());
}

#[test]
fn job_payload_carries_no_text_and_matches_swift_wire_form() {
    let (engine, store, _storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    let rec = store.put("Job-driven content.", "drawer-q", NOW).unwrap();
    let job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: "drawer-q".into(),
            revision: rec.revision,
            digest: rec.digest.clone(),
        },
        Some("7".to_string()),
    );
    let payload = serde_json::to_string(&job).unwrap();
    assert!(!payload.contains("Job-driven content"));
    assert!(payload.contains("\"contentID\":\"drawer-q\""));
    assert!(payload.contains("\"kind\":\"upsert\""));

    let decoded: ContentIndexJob = serde_json::from_str(&payload).unwrap();
    engine.process_job(&decoded, NOW).unwrap();
    assert_eq!(engine.indexed_content_ids().unwrap(), vec!["drawer-q"]);
    let hits = engine.recall("job-driven", 10).unwrap();
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("drawer-q"));
}

#[test]
fn reindex_reindexes_every_active_content_row() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    store.put("Alpha doc.", "a", NOW).unwrap();
    store.put("Beta doc.", "b", NOW).unwrap();
    engine.reindex(NOW).unwrap();
    assert_eq!(engine.indexed_content_ids().unwrap(), vec!["a", "b"]);

    // Forced rewrite churns surrogate vector ids; logical bytes identical.
    let mut exclusions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    exclusions.insert(
        "vectors".to_string(),
        ["id"].iter().map(|s| s.to_string()).collect(),
    );
    let before = capture_inventory(&storage, &["vectors"], &exclusions).unwrap();
    engine.reindex(NOW).unwrap();
    let after = capture_inventory(&storage, &["vectors"], &exclusions).unwrap();
    assert_eq!(before, after);
}
