// codechi:test rit
// Past 150 lines: BundleStore insert and read-back cases cover the store's read surface.
use super::*;

#[test]
fn insert_and_get_roundtrip() {
    let _guard = shared_lock();
    let store = make_store();
    let c = sample_chunk("src-A", 0, "hello world", 100);
    let target_id = c.id;
    store.insert(std::slice::from_ref(&c), FILED_MILLIS).expect("insert");
    let fetched = store.get(target_id, None).expect("get").expect("must exist");
    assert_eq!(fetched.id, target_id);
    assert_eq!(fetched.source_id, "src-A");
    assert_eq!(fetched.text, "hello world");
    assert_eq!(fetched.start_offset, 0);
    assert_eq!(fetched.length, "hello world".len());
}

#[test]
fn get_returns_none_for_unknown_id() {
    let store = make_store();
    let result = store.get(Uuid::new_v4(), None).expect("get");
    assert!(result.is_none());
}

#[test]
fn get_many_spans_more_ids_than_one_statement_binds() {
    let _guard = shared_lock();
    let store = make_store();
    // 901 ids, one more than IN_LIST_CHUNK_SIZE (900) per statement, take two
    // statements; a repeated id must still return its chunk once.
    let chunks: Vec<Chunk> = (0..901)
        .map(|i| sample_chunk("src-many", 0, &format!("chunk {i}"), 100 + i as i64))
        .collect();
    store.insert(&chunks, FILED_MILLIS).expect("insert");
    let mut ids: Vec<Uuid> = chunks.iter().map(|c| c.id).collect();
    ids.push(chunks[0].id);
    let fetched = store.get_many(&ids, None).expect("get_many");
    assert_eq!(fetched.len(), 901);
    let got: std::collections::HashSet<Uuid> = fetched.iter().map(|c| c.id).collect();
    let want: std::collections::HashSet<Uuid> = chunks.iter().map(|c| c.id).collect();
    assert_eq!(got, want);
}

#[test]
fn active_chunks_skips_more_suppressed_sources_than_one_list_binds() {
    let _guard = shared_lock();
    let store = make_store();
    // 901 suppressed sources (more than IN_LIST_CHUNK_SIZE) interleaved
    // with live ones; the read must return the live chunks in hlc order up
    // to the limit. The read pages IN_LIST_CHUNK_SIZE rows at a time; the
    // live rows (odd indices outside 100..900) sit on both pages.
    let is_live = |i: usize| i % 2 == 1 && !(100..900).contains(&i);
    let chunks: Vec<Chunk> = (0..1_001)
        .map(|i| {
            let source = if is_live(i) { format!("live-{i}") } else { format!("removed-{i}") };
            sample_chunk(&source, 0, &format!("c{i}"), 1_000 + i as i64)
        })
        .collect();
    store.insert(&chunks, FILED_MILLIS).expect("insert");
    let removed: std::collections::HashSet<String> =
        (0..1_001).filter(|&i| !is_live(i)).map(|i| format!("removed-{i}")).collect();
    assert_eq!(removed.len(), 901);
    let live = store.active_chunks_limited(5, &removed).expect("active chunks");
    let texts: Vec<&str> = live.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, vec!["c1", "c3", "c5", "c7", "c9"]);
    let all = store.active_chunks_limited(5_000, &removed).expect("active chunks");
    assert_eq!(all.len(), 100);
    assert!(all.iter().all(|c| c.source_id.starts_with("live-")));
}

#[test]
fn chunks_for_source_orders_by_start_offset_ascending() {
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-B", 200, "second", 200);
    let c2 = sample_chunk("src-B", 0, "first", 100);
    let c3 = sample_chunk("src-B", 100, "middle", 150);
    store.insert(&[c1, c2, c3], FILED_MILLIS).expect("insert");
    let ordered = store.chunks_for_source("src-B", None).expect("query");
    assert_eq!(ordered.len(), 3);
    assert_eq!(ordered[0].text, "first");
    assert_eq!(ordered[1].text, "middle");
    assert_eq!(ordered[2].text, "second");
}

#[test]
fn get_many_returns_requested_chunks() {
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-C", 0, "alpha", 1);
    let c2 = sample_chunk("src-C", 10, "beta", 2);
    let c3 = sample_chunk("src-C", 20, "gamma", 3);
    let ids = vec![c1.id, c3.id];
    store.insert(&[c1, c2, c3], FILED_MILLIS).expect("insert");
    let fetched = store.get_many(&ids, None).expect("get_many");
    assert_eq!(fetched.len(), 2);
    let texts: std::collections::HashSet<&str> = fetched.iter().map(|c| c.text.as_str()).collect();
    assert!(texts.contains("alpha"));
    assert!(texts.contains("gamma"));
    assert!(!texts.contains("beta"));
}

#[test]
fn insert_idempotent_on_duplicate_id() {
    // The chunks table is append-only and content-addressed by id.
    // A second insert of the same id, even with different content, is
    // a silent no-op: the first write wins and the stored row is not
    // mutated. This is the invariant the sync layer's AppendOnly
    // conflict policy relies on.
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-E", 0, "original", 1);
    let id = c1.id;
    store.insert(&[c1], FILED_MILLIS).expect("first insert");

    let dup = Chunk::new(
        id,
        "src-E",
        0,
        12,
        "changed text",
        HLC {
            physical_time: 200,
            logical_count: 0,
            node_id: 1,
        },
        BTreeMap::new(),
    );
    store
        .insert(&[dup], FILED_MILLIS)
        .expect("second insert is a no-op, not an error");

    assert_eq!(store.count(None).expect("count"), 1);
    let fetched = store.get(id, None).expect("get").expect("must exist");
    assert_eq!(fetched.text, "original");
}

#[test]
fn metadata_roundtrips_through_json() {
    let _guard = shared_lock();
    let store = make_store();
    let hlc = HLC {
        physical_time: 1,
        logical_count: 0,
        node_id: 1,
    };
    let mut metadata = BTreeMap::new();
    metadata.insert("k1".into(), "v1".into());
    metadata.insert("k2".into(), "v2 with spaces".into());
    let c = Chunk::new(
        Uuid::new_v4(),
        "src-meta",
        0,
        4,
        "test",
        hlc,
        metadata.clone(),
    );
    let id = c.id;
    store.insert(&[c], FILED_MILLIS).expect("insert");
    let fetched = store.get(id, None).expect("get").expect("must exist");
    assert_eq!(fetched.metadata, metadata);
}

#[test]
fn all_chunks_returns_all_inserted() {
    let _guard = shared_lock();
    let store = make_store();
    let c1 = sample_chunk("src-F", 0, "one", 1);
    let c2 = sample_chunk("src-G", 0, "two", 2);
    let c3 = sample_chunk("src-H", 0, "three", 3);
    store.insert(&[c1, c2, c3], FILED_MILLIS).expect("insert");
    let all = store.all_chunks(None).expect("all");
    assert_eq!(all.len(), 3);
}
