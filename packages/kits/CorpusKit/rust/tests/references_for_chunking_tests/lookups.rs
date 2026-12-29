// codechi:test rit
use super::*;

#[test]
fn references_for_repeated_ids_return_each_reference_once() {
    // Seed through the raw storage; the trace is attached only for the lookup.
    let (storage, _scratch) = seeded_storage(900);
    let trace = Arc::new(InListTrace::default());
    let store = CorpusProviderCountsStore::new(Arc::new(TracingStorage {
        inner: storage,
        trace: Arc::clone(&trace),
    }));
    // 901 entries: the 900 distinct ids, then id 0 again. The repeat is what
    // de-duplication exists for. Without it the lookup binds 901 ids and splits
    // them into a 900-id statement and a 1-id statement, so id 0's row is read
    // twice. The returned map still holds 900 entries, so only the statements
    // show the difference.
    let expected: BTreeSet<String> = (0..900).map(content_id).collect();
    let ids: Vec<String> = (0..900).map(content_id).chain([content_id(0)]).collect();
    let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let found = store
        .references_for(MODEL_ID, MODEL_VERSION, &id_refs)
        .expect("references_for");

    // The result: every distinct id once, with this generation's reference.
    // Id 0 also has a 9.9.9 row with the same revision and digest;
    // the returned model version must still be this generation's.
    assert_eq!(found.len(), 900);
    assert_eq!(found.keys().cloned().collect::<BTreeSet<String>>(), expected);
    for i in [0, 450, 899] {
        let r = &found[&content_id(i)];
        assert_eq!(r.revision, i as i64);
        assert_eq!(r.digest, format!("digest-{i}"));
        assert_eq!(r.model_version, MODEL_VERSION);
    }

    // The statements: one statement of 900 distinct ids, no repeat bound.
    let statements = trace.statements();
    assert_eq!(statements.iter().map(Vec::len).collect::<Vec<usize>>(), vec![900]);
    let sent: Vec<String> = statements.concat();
    assert_eq!(sent.len(), 900);
    assert_eq!(sent.iter().cloned().collect::<BTreeSet<String>>(), expected);
}

#[test]
fn references_for_empty_and_unknown_ids() {
    // Only content-000001 must exist for the mixed known/unknown lookup.
    let (store, _scratch) = seeded_store(2);
    assert!(store.references_for(MODEL_ID, MODEL_VERSION, &[]).unwrap().is_empty());
    let found = store
        .references_for(MODEL_ID, MODEL_VERSION, &["no-such-id", "content-000001"])
        .unwrap();
    assert_eq!(found.len(), 1);
}
