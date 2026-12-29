// codechi:test rit
// Past 150 lines: the S-259 composition-intent cases and the expunge and reconcile work that record decides, eight tests over one composition record.
use super::*;

/// S-259 item 1: the composition durably records the intent before the public enable runs, and
/// finalizes it to Initialized after the enable succeeds.
#[test]
fn intent_persists_before_public_enable() {
    let estate = Estate::open("intent-before");
    let seen = Arc::new(Mutex::new(None));
    let mut probe = ProbeEngine { seen_during_enable: Arc::clone(&seen), refuse: false };

    CorpusKitSync::enable(
        &mut probe,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("enable the probe engine");

    assert_eq!(
        *seen.lock().expect("probe lock"),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "the intent is durable before the public enable runs"
    );
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "a successful enable finalizes the intent"
    );
}

/// S-259: a refused enable leaves the intent recorded, and a reopen still shows it, so a retry
/// resolves it rather than forgetting the schema the composition initialized.
#[test]
fn failed_enable_retains_intent_across_reopen() {
    let estate = Estate::open("enable-refused");
    let mut engine = federation_engine();
    engine
        .enable(CorpusKitSync::manifest(ZONE), Arc::clone(&estate.storage))
        .expect("enable the engine directly");

    let refused = CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    );
    assert!(refused.is_err(), "a second enable of a running engine is refused");
    drop(engine);

    let estate = estate.reopen();
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "the intent survives the refused enable and a reopen"
    );
}

/// S-259: disable keeps the record, and a later enable never downgrades an established
/// Initialized record.
#[test]
fn disabled_initialized_engine_remains_recorded() {
    let estate = Estate::open("disabled-recorded");
    let mut engine = federation_engine();
    CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("enable the federation engine");
    engine.disable().expect("disable the federation engine");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "disable keeps the Initialized record"
    );

    CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("re-enable the federation engine");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "a re-enable never downgrades the record"
    );
}

/// S-259: an engine the composition never initialized has no record, owes no fence, and needs no
/// side schema. The standalone corpus still ingests and expunges without one.
#[test]
fn never_initialized_engine_needs_no_side_schema() {
    let _guard = shared_lock();
    let estate = Estate::open("never-initialized");
    let corpus = estate.corpus();
    assert_eq!(federation_state(&estate.storage), None, "no engine was initialized");
    assert!(
        !estate.storage.table_exists("_fed_outbox").expect("probe the outbox table"),
        "no Federation side schema exists"
    );

    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest with no engine initialized");
    corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge needs no engine side schema");
    assert!(CorpusErasureStore::new(Arc::clone(&estate.storage)).erasure_stamp(SOURCE_S).expect("read").is_some());
}

/// SPEC § 13.5 and § 13.9 rule 7; twins: CorpusSyncEngineStateTests.neverInitializedEngineNeedsNoSideSchema and coveredPendingSkewRetiresWithErasure.
#[test]
fn erasures_leave_never_initialized_federation_schema_absent() {
    let _guard = shared_lock();
    let estate = Estate::open("never-erasure");
    let corpus = estate.corpus();
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).unwrap();
    corpus.expunge(SOURCE_S, T_EXPUNGE).unwrap();
    let sender = Estate::open("never-erasure-sender");
    sender.corpus().expunge(SOURCE_T, T_EXPUNGE).unwrap();
    let rows = sender.storage.row_store().query("corpus_erasures", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    CorpusInboundSyncStorage::new(Arc::clone(&estate.storage)).row_store()
        .upsert_sync("corpus_erasures", rows[0].values.clone(), &["id".into()]).unwrap();
    assert_eq!(federation_state(&estate.storage), None);
    let connection = persistence_kit::sqlite_open_v2(
        estate.scratch.0.join("estate.sqlite3").to_str().unwrap(),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    ).unwrap().unwrap();
    let count: i64 = connection.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name GLOB '_fed_*'",
        [], |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 0, "erasure must not create any Federation side table");
}

/// S-259: an unresolved intent refuses expunge with an operational error and writes nothing. The
/// error is not a constraint violation, so a replay can still retry the intent. The store refuses
/// with `StorageError::BackendUnavailable`; `Corpus::expunge` returns it as `StoreUnavailable` under
/// R-220 (an error CorpusKit does not classify) with the operation context and `Debug` text, where Swift rethrows it unchanged.
#[test]
fn unresolved_intent_refuses_expunge_without_writes() {
    let _guard = shared_lock();
    let estate = Estate::open("unresolved");
    let corpus = estate.corpus();
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    let chunks_before = chunk_ids(&estate.storage, SOURCE_S);

    let mut failing = ProbeEngine { seen_during_enable: Arc::new(Mutex::new(None)), refuse: true };
    let refused = CorpusKitSync::enable(
        &mut failing,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    );
    assert!(refused.is_err(), "the probe refuses to enable");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "the unresolved intent is retained"
    );

    match corpus.expunge(SOURCE_S, T_EXPUNGE) {
        Err(CorpusKitError::StoreUnavailable(message)) => assert_eq!(
            message,
            "expunge initialized engines: BackendUnavailable { reason: \"sync initialization intent is unresolved; retry public initialization\" }"
        ),
        other => panic!("an unresolved intent refuses expunge with StoreUnavailable, got {other:?}"),
    }
    assert!(
        CorpusErasureStore::new(Arc::clone(&estate.storage)).erasure_stamp(SOURCE_S).expect("read").is_none(),
        "the refused expunge writes no erasure"
    );
    assert_eq!(chunk_ids(&estate.storage, SOURCE_S), chunks_before, "the refused expunge writes no chunk change");
}

/// S-256 item 1 with S-259: a Federation engine that the composition initialized and then disabled
/// is still fenced at expunge, because the record, not the enabled state, decides.
#[test]
fn expunge_fences_covered_keys_of_an_initialized_disabled_engine() {
    let _guard = shared_lock();
    let estate = Estate::open("disabled-fenced");
    let corpus = estate.corpus();
    let mut engine = federation_engine();
    CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("enable the federation engine");
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    let keys = chunk_ids(&estate.storage, SOURCE_S);
    engine.disable().expect("disable the federation engine");

    corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S");
    assert_eq!(
        newly_fenced(&estate.storage, "chunks", &keys),
        0,
        "the covered keys of an initialized, disabled engine are fenced at expunge (S-259 item 1)"
    );
}

/// S-251 item 3: `reconcile_erasure_derived_state` runs the recall removal for exactly the covered
/// chunk ids, leaves an uncovered source retrievable, and is idempotent on a retry.
/// No Swift twin by name: Swift proves exact removal in `s251InterruptedCleanupRemainsHiddenAndRetryRemovesExactIDsAcrossAllModels`.
#[test]
fn reconcile_removes_exactly_the_covered_derived_state() {
    let _guard = shared_lock();
    let receiver = Estate::open("reconcile-receiver");
    let corpus = receiver.corpus();
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("B ingests S");
    corpus.ingest(TEXT_T, SOURCE_T, T_INGEST).expect("B ingests T");

    let elsewhere = Estate::open("reconcile-elsewhere");
    elsewhere.corpus().expunge(SOURCE_S, T_EXPUNGE).expect("expunge S elsewhere");
    let seam = CorpusInboundSyncStorage::new(Arc::clone(&receiver.storage));
    let predicate = StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(SOURCE_S.into()));
    for row in elsewhere
        .storage
        .row_store()
        .query("corpus_erasures", Some(&predicate), &[], None, None)
        .expect("read the erasure rows")
    {
        seam.row_store()
            .upsert_sync("corpus_erasures", row.values, &["id".to_string()])
            .expect("deliver the erasure through the seam");
    }

    corpus.reconcile_erasure_derived_state().expect("reconcile after the erasure");
    let hits = corpus.bm25_top_k_by_source(QUERY, 10).expect("keyword recall");
    assert_eq!(
        hits.iter().map(|(source, _)| source.as_str()).collect::<Vec<_>>(),
        vec![SOURCE_T],
        "reconcile removes the covered source's derived state and keeps T"
    );
    corpus.reconcile_erasure_derived_state().expect("a retried reconcile succeeds");
}
