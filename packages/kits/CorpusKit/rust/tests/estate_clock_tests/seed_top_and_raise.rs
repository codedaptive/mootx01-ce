// codechi:test rit
// Past 150 lines: the four cases at the top of the estate clock (G4 seed at the top, R7 raise while unseeded, the 513-item refusals of a batch and of a sharded import).
use super::*;

/// Gate G4: a clock seeded at the true top refuses its first send. The seam is the raw top row
/// (`write_raw_top_row`). A Corpus opened over that storage seeds from it, and its first ingest needs
/// physical time past i64::MAX. The ingest is refused with CounterExhausted, and no chunk is written.
#[test]
fn seed_at_the_true_top_refuses_the_first_send() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("true-top");
    let storage = open_sqlite_estate(&scratch);
    write_raw_top_row(&storage, i32::MAX);

    let corpus = open_corpus(&storage);
    let refused = corpus.ingest("First document after the top.", "doc-top", 1_000);
    assert!(
        matches!(refused, Err(CorpusKitError::CounterExhausted)),
        "the first send past the top must be refused, got {refused:?}"
    );

    let store = BundleStore::open(Arc::clone(&storage)).expect("open bundle store");
    assert_eq!(store.count(None).expect("count chunks"), 1, "only the raw top row is in the estate");
    assert!(store.chunks_for_source("doc-top", None).expect("read chunks").is_empty());
}

/// Gate R7 (build contract § 10): a clock raise while the chunk clock is unseeded is remembered
/// and applied when the seed installs, so the seed is the greater of the persisted seed and the
/// remembered floor. The raise comes from an erasure applied through the inbound seam inside a
/// transaction block that then rolls back: the clock is raised to E, but no erasure row is
/// persisted, so the storage seed a Corpus reads afterwards lies below E. The Corpus's first
/// stamp, at an instant before E, must still come after E.
#[test]
fn raise_while_unseeded_is_applied_when_the_seed_installs() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("raise-unseeded");
    let storage = open_sqlite_estate(&scratch);
    // The seam's erasure write needs the chunk tables and the erasure table; no Corpus is open,
    // so the clock stays unseeded.
    BundleStore::open(Arc::clone(&storage)).expect("declare the chunk tables");
    storage.migrate(&CorpusErasureStore::schema_declaration()).expect("declare the erasure table");

    let e = HLC::new(LATER_MILLIS, 7, 2);
    let seam = CorpusInboundSyncStorage::new(Arc::clone(&storage));
    let rolled_back = seam.transaction(persistence_kit::IsolationLevel::Serializable, &mut |transaction| {
        let values = BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(erasure_uuid("erased-source", e))),
            ("source_id".to_string(), TypedValue::Text("erased-source".into())),
            ("physical_time".to_string(), TypedValue::Int(e.physical_time)),
            ("logical_count".to_string(), TypedValue::Int(i64::from(e.logical_count))),
            ("node_id".to_string(), TypedValue::Int(i64::from(e.node_id))),
        ]);
        transaction.row_store().upsert_sync("corpus_erasures", values, &["id".to_string()])?;
        Err(persistence_kit::StorageError::BackendError { underlying: "roll the block back".into() })
    });
    assert!(rolled_back.is_err(), "the block rolls back");
    assert!(
        CorpusErasureStore::new(Arc::clone(&storage)).all_erasures().expect("read erasures").is_empty(),
        "no erasure row persists, so the storage seed is below E"
    );

    open_corpus(&storage).ingest("First document after the raise.", "doc-after-raise", EARLIER_MILLIS)
        .expect("ingest after the raise");
    let stamp = stamps_by_source(&storage)["doc-after-raise"];
    assert!(
        (stamp.physical_time, stamp.logical_count) > (e.physical_time, e.logical_count),
        "the first stamp {stamp:?} must come after the floor {e:?} raised while unseeded"
    );
}

mod late_window_refusal {
    use super::*;

    /// Every committed bundle window is keyword-searchable: a batch ingest commits each window's
    /// keyword postings in the same transaction as its bundle rows, so a refusal in a later window
    /// leaves the earlier windows whole. Logical 65023 leaves exactly 512 stamps before exhaustion,
    /// so 513 one-chunk items are the smallest fixture that commits a full window then refuses. The
    /// Swift twin is `lateWindowRefusalKeepsCommittedWindowsSearchable`, with the same assertions.
    #[test]
    fn late_window_refusal_keeps_committed_windows_searchable() {
        let _guard = shared_lock();
        let scratch = ScratchDir::new("late-window-refusal");
        let storage = open_sqlite_estate(&scratch);
        write_raw_top_row(&storage, 65023);
        let corpus = open_corpus(&storage);
        let items: Vec<_> = (1..=513).map(|index| {
            let text = match index {
                1 => "firstwindowwitness".to_string(),
                513 => "lastwindowwitness".to_string(),
                _ => format!("Window payload item {index}."),
            };
            (text, format!("late-window-{index}"), 1_000)
        }).collect();
        let refused = corpus.ingest_batch(&items);
        assert!(matches!(refused, Err(CorpusKitError::CounterExhausted)),
            "the second bundle window must refuse, got {refused:?}");
        let store = BundleStore::open(Arc::clone(&storage)).expect("open bundle store");
        assert_eq!(store.count(None).expect("count chunks"), 513, "raw seed plus the first 512-item window");
        assert_eq!(store.chunks_for_source("late-window-1", None).expect("first item").len(), 1);
        assert!(store.chunks_for_source("late-window-513", None).expect("last item").is_empty());
        let first_hits: Vec<String> = corpus.bm25_top_k_by_source("firstwindowwitness", 10).expect("keyword recall")
            .into_iter().map(|(source_id, _)| source_id).collect();
        assert_eq!(first_hits, vec!["late-window-1".to_string()],
            "the committed window's item is keyword-found");
        assert!(corpus.bm25_top_k_by_source("lastwindowwitness", 10).expect("keyword recall").is_empty(),
            "the refused window's item is not keyword-found");
        assert_eq!(storage.row_store().query("iix_doclens", None, &[], None, None)
            .expect("read durable keyword document rows").len(), 512,
            "the committed window's keyword document rows are durable");
    }

    /// The sharded import stamps every item before its first bundle window, so a refusal anywhere
    /// in the import writes no bundle row and merges no shard postings. The same 513-item fixture as
    /// above goes through the public `ingest_batch_import`, which sends every SQLite estate to the
    /// sharded body (no item-count threshold). A file planted under the estate's shard prefix is
    /// deleted only by the sharded body's stale-shard sweep, which proves the route. The Swift twin
    /// is `shardedImportRefusalWritesNoBundlesOrPostings`, with the same assertions.
    #[test]
    fn sharded_import_refusal_writes_no_bundles_or_postings() {
        let _guard = shared_lock();
        let scratch = ScratchDir::new("sharded-import-refusal");
        let storage = open_sqlite_estate(&scratch);
        let probe = plant_shard_sweep_probe(&scratch);
        write_raw_top_row(&storage, 65023);
        let corpus = open_corpus(&storage);
        let items: Vec<_> = (1..=513).map(|index| {
            let text = match index {
                1 => "firstimportwitness".to_string(),
                513 => "lastimportwitness".to_string(),
                _ => format!("Import payload item {index}."),
            };
            (text, format!("sharded-import-{index}"), 1_000)
        }).collect();
        let refused = corpus.ingest_batch_import(&items);
        assert!(matches!(refused, Err(CorpusKitError::CounterExhausted)),
            "the import must refuse at the top, got {refused:?}");
        assert!(!probe.exists(),
            "the import on a SQLite estate must take the sharded body, whose sweep deletes the probe");
        let store = BundleStore::open(Arc::clone(&storage)).expect("open bundle store");
        assert_eq!(store.count(None).expect("count chunks"), 1, "only the raw seed row is stored");
        assert!(store.chunks_for_source("sharded-import-1", None).expect("first item").is_empty());
        assert!(store.chunks_for_source("sharded-import-513", None).expect("last item").is_empty());
        assert!(storage.row_store().query("iix_termfreqs", None, &[], None, None)
            .expect("read durable keyword postings").is_empty(),
            "no shard's keyword postings are merged");
        assert!(storage.row_store().query("iix_doclens", None, &[], None, None)
            .expect("read durable keyword document rows").is_empty(),
            "no shard's keyword document rows are merged");
        assert!(corpus.bm25_top_k_by_source("firstimportwitness", 10).expect("keyword recall").is_empty());
        assert!(corpus.bm25_top_k_by_source("lastimportwitness", 10).expect("keyword recall").is_empty());
        let seed_rows: Vec<_> = storage.row_store().query("chunks", None, &[], None, None)
            .expect("read chunk rows")
            .into_iter()
            .filter(|row| row.get("source_id") == Some(&TypedValue::Text("raw-top".into())))
            .collect();
        assert_eq!(seed_rows.len(), 1);
        assert_eq!(seed_rows[0].get("physical_time"), Some(&TypedValue::Int(i64::MAX)), "the seed row is unchanged");
        assert_eq!(seed_rows[0].get("logical_count"), Some(&TypedValue::Int(65023)), "the seed row is unchanged");
    }
}
