// codechi:test rit
use super::*;

// ── S256: the fence past the bind limit, and the rollback of a failed fence ─

/// S256 rollback: a failed fence read rolls back the whole expunge, so the canonical text, hash,
/// root, erasure fact, outbox and fence are unchanged. The fault is armed on the fence table's
/// reads, and the expunge must fail on that read (an expunge that succeeds never reached the fence
/// store, which is the wiring this gate is checking for).
#[test]
fn s256_fence_failure_rolls_back_the_expunge_transaction() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("s256-rollback");
    let base = open_estate(&scratch);
    let cell = FaultCell::for_table("_fed_outbound_fence");
    let storage: Arc<dyn Storage> = Arc::new(FaultingStorage::new(Arc::clone(&base), cell.clone()));
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    CorpusKitSync::enable(&mut engine, corpus_kit::CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE), Arc::clone(&storage)).expect("enable the federation engine");
    let appends = outbox_appends(&base);
    corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest S");
    corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("ingest T");
    let deadline = Instant::now() + Duration::from_secs(5);
    while outbox_queued_on(&base, "chunks") == 0 {
        if appends.recv_timeout(deadline.saturating_duration_since(Instant::now())).is_err() {
            break;
        }
    }
    assert!(outbox_queued_on(&base, "chunks") > 0, "the chunks are queued before the expunge");
    let before = fence_state_of(&base, SOURCE_S, SOURCE_T);

    cell.arm(StorageError::BackendError { underlying: "injected fence fault".into() });
    let outcome = corpus.expunge(SOURCE_S, T_EXPUNGE);
    cell.disarm();
    let error = match outcome {
        Ok(()) => panic!("the expunge succeeded, so its transaction never read the fence store"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("injected fence fault"), "the expunge failed on the fence read: {error}");
    assert_eq!(
        fence_state_of(&base, SOURCE_S, SOURCE_T),
        before,
        "the rollback leaves text, hash, root, erasure fact, outbox and fence unchanged"
    );
    assert!(
        CorpusErasureStore::new(Arc::clone(&base)).erasure_stamp(SOURCE_S).expect("read the erasure stamp").is_none(),
        "no erasure fact survives the rolled-back expunge"
    );
}
