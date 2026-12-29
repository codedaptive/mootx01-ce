// codechi:test rit
use super::*;

#[test]
fn derived_keys_are_canonical_content_ids() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    store
        .put("The moon landing was in 1969.", "drawer-moon", NOW)
        .unwrap();
    store
        .put("Rust ownership isolates state.", "drawer-rust", NOW)
        .unwrap();
    engine.index_content("drawer-moon", NOW).unwrap();
    engine.index_content("drawer-rust", NOW).unwrap();

    // Vector rows are keyed by the content IDs THEMSELVES; the BM25 keying
    // is proved via recall below.
    let expected: BTreeSet<String> = ["drawer-moon", "drawer-rust"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(item_ids(&storage, "vectors", "item_id"), expected);

    // No legacy copy lane exists in this estate. Absence is read from the
    // catalog: a row read on an undeclared table fails whether or not it exists.
    assert!(!storage.table_exists("chunks").expect("table_exists chunks"));

    // Recall returns the content ID directly; BM25 frontier too.
    let hits = engine.recall("moon landing", 10).unwrap();
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("drawer-moon"));
    assert!(hits.first().unwrap().evidence.is_none());
    let keyword = engine.bm25_top_k("ownership isolates", 5).unwrap();
    assert_eq!(
        keyword.first().map(|(id, _)| id.as_str()),
        Some("drawer-rust")
    );

    let indexed: Vec<CorpusContentId> = engine.indexed_content_ids().unwrap();
    assert_eq!(indexed, vec!["drawer-moon", "drawer-rust"]);
}

#[test]
fn stale_job_is_rejected_without_checkpoint_advance() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    let rev1 = store.put("First revision.", "drawer-1", NOW).unwrap();
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "drawer-1".into(),
                revision: rev1.revision,
                digest: rev1.digest.clone(),
            },
            Some("1"),
            NOW,
        )
        .unwrap();

    let rev2 = store.put("Second revision.", "drawer-1", NOW).unwrap();

    // Replaying the rev-1 job is stale: rejected, checkpoint + cursor stay.
    let result = engine.apply_change(
        &CorpusContentChange::Upsert {
            id: "drawer-1".into(),
            revision: rev1.revision,
            digest: rev1.digest.clone(),
        },
        Some("9"),
        NOW,
    );
    assert!(matches!(result, Err(CorpusKitError::StaleRevision(_))));
    let checkpoint = CorpusIndexStateStore::new(Arc::clone(&storage))
        .state("drawer-1")
        .unwrap()
        .unwrap();
    assert_eq!(checkpoint.revision, rev1.revision);
    assert_eq!(engine.applied_feed_cursor().unwrap(), Some("1".to_string()));

    // The rev-2 job applies cleanly.
    engine
        .apply_change(
            &CorpusContentChange::Upsert {
                id: "drawer-1".into(),
                revision: rev2.revision,
                digest: rev2.digest.clone(),
            },
            Some("2"),
            NOW,
        )
        .unwrap();
    let checkpoint = CorpusIndexStateStore::new(Arc::clone(&storage))
        .state("drawer-1")
        .unwrap()
        .unwrap();
    assert_eq!(checkpoint.revision, rev2.revision);
    assert_eq!(checkpoint.digest, rev2.digest);
    assert_eq!(engine.applied_feed_cursor().unwrap(), Some("2".to_string()));
}

#[test]
fn replaying_the_same_revision_changes_no_derived_bytes() {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    let rec = store.put("Idempotent content.", "drawer-i", NOW).unwrap();
    let change = CorpusContentChange::Upsert {
        id: "drawer-i".into(),
        revision: rec.revision,
        digest: rec.digest.clone(),
    };
    engine.apply_change(&change, Some("1"), NOW).unwrap();
    let tables = ["vectors", "corpus_index_state"];
    let before = capture_inventory(&storage, &tables, &BTreeMap::new()).unwrap();
    engine.apply_change(&change, Some("1"), NOW).unwrap();
    let after = capture_inventory(&storage, &tables, &BTreeMap::new()).unwrap();
    assert_eq!(before, after);
}
