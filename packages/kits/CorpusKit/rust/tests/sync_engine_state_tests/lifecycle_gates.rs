// codechi:test rit
use super::*;

/// S-259 finalization: a failed finalization write fails the composition enable, retains the
/// intent, disables the engine once, and a normal retry finalizes the record. The fault is armed
/// after the real Federation enable returns, so it lands on the composition's own write.
#[test]
fn failed_finalization_disables_and_retains_intent() {
    let estate = Estate::open("finalize");
    let log = Arc::new(WriteLog::default());
    let storage: Arc<dyn Storage> = Arc::new(FaultingWrites { base: Arc::clone(&estate.storage), log: Arc::clone(&log) });
    let mut engine = observed_engine(&log, Some(STATE_TABLE));

    let thrown = CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&storage),
    );
    assert!(thrown.is_err(), "a failed finalization fails the composition enable: {thrown:?}");
    assert_eq!(log.faults(), 1, "the one faulted write is the finalization write");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "the intent is retained after the failed finalization"
    );
    assert_eq!(engine.disables, 1, "the failed finalization disables the engine once");

    log.disarm();
    CorpusKitSync::enable(&mut engine, CorpusSyncEngineKind::Federation, CorpusKitSync::manifest(ZONE), storage)
        .expect("the normal retry completes");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "the retry finalizes the record"
    );
}

/// S-259 pending skew during enable: the composition's first enable, at the schema the held
/// record names, does not write the erasure. No corpus_erasures write reaches storage while the
/// intent is unresolved, the held entry stays queued, and the enable still finalizes.
#[test]
fn pending_skew_during_enable_is_retained_for_retry() {
    let estate = seeded_receiver("skew-enable");
    let log = Arc::new(WriteLog::default());
    let storage: Arc<dyn Storage> = Arc::new(FaultingWrites { base: Arc::clone(&estate.storage), log: Arc::clone(&log) });
    let mut engine = observed_engine(&log, None);
    let erasure_writes_before = log.attempts_on(ERASURE_TABLE);

    let outcome = CorpusKitSync::enable(&mut engine, CorpusSyncEngineKind::Federation, future_manifest(), storage);
    assert!(outcome.is_ok(), "the composition enable does not throw on a held record: {outcome:?}");
    assert_eq!(
        log.attempts_on(ERASURE_TABLE) - erasure_writes_before,
        0,
        "no corpus_erasures write reaches storage while the intent is unresolved"
    );
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "the enable finalizes the record"
    );
    assert_eq!(held_skew_count(&estate.storage), 1, "the held entry is kept for the retry");
    let stamp = CorpusErasureStore::new(Arc::clone(&estate.storage))
        .erasure_stamp(SOURCE_S)
        .expect("read the erasure stamp");
    assert_eq!(stamp, None, "no erasure is stored before the retry");
}

/// S-259 retry: after the first enable finalizes with the record still held, a public disable and
/// a re-enable at the matching schema do not downgrade Initialized, and the retained record is
/// applied and removed on the retry.
#[test]
fn initialized_retry_applies_retained_pending_skew() {
    let estate = seeded_receiver("skew-retry");
    let log = Arc::new(WriteLog::default());
    let storage: Arc<dyn Storage> = Arc::new(FaultingWrites { base: Arc::clone(&estate.storage), log: Arc::clone(&log) });
    let mut engine = observed_engine(&log, None);

    CorpusKitSync::enable(&mut engine, CorpusSyncEngineKind::Federation, future_manifest(), Arc::clone(&storage))
        .expect("the first enable completes");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "the first enable finalizes"
    );
    assert_eq!(held_skew_count(&estate.storage), 1, "the schema-3 record stays held through the first enable");

    engine.disable().expect("the public disable completes");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "a public disable keeps Initialized"
    );

    CorpusKitSync::enable(&mut engine, CorpusSyncEngineKind::Federation, future_manifest(), storage)
        .expect("the re-enable completes");
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "a re-enable never downgrades Initialized to the intent"
    );
    assert_eq!(held_skew_count(&estate.storage), 0, "the retained record is applied and removed on the retry");
    let stamp = CorpusErasureStore::new(Arc::clone(&estate.storage))
        .erasure_stamp(SOURCE_S)
        .expect("read the erasure stamp");
    assert_eq!(stamp, Some(HLC::new(100, 0, 1)), "the retained erasure is stored on the retry");
}
