// codechi:test rit
// Past 150 lines: the two § 13.4 lifecycle-guard cases of the inbound seam; the first covers every lifecycle state the guard reads.
use super::*;

/// SPEC § 13.4: the seam reads the composition's lifecycle inside the write's own transaction, against
/// the storage instance a public enable bound. A resolved lifecycle admits a new row and no-ops a held
/// `{id}`-only duplicate. An unresolved intent, an unreadable lifecycle row, or an initialized record on a
/// reopened storage that no public enable has bound refuses each new or duplicate chunk with
/// `BackendUnavailable` and writes nothing; an injected fault on the lifecycle read is a `BackendError`. A malformed or missing id is a constraint violation
/// before lifecycle access, including when that access would fail. These are direct seam calls,
/// not sync-transport delivery; the read fault stays armed until explicitly disarmed.
#[test]
fn guarded_chunk_requires_resolved_lifecycle() {
    let _guard = shared_lock();

    let none = Estate::open("guarded-none");
    let none_spied = Spied::over(&none);
    let seeded = seed_held_chunk(&none_spied.storage);
    assert_admitted("no engine record", &none_spied, &seeded, 1);
    assert_malformed_refused("no engine record", &none_spied, &seeded);

    let ready = Estate::open("guarded-ready");
    let ready_spied = Spied::over(&ready);
    let seeded = seed_held_chunk(&ready_spied.storage);
    let mut engine = federation_engine();
    CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&ready_spied.storage),
    )
    .expect("enable the federation engine");
    assert_admitted("completed binding", &ready_spied, &seeded, 1);
    assert_malformed_refused("completed binding", &ready_spied, &seeded);
    assert_caller_abort_leaves_no_row(&ready_spied, &seeded, fresh_key(13));

    let faults_before = ready_spied.log.read_faults();
    ready_spied.log.arm_reads(STATE_TABLE);
    assert_refused("unreadable lifecycle", &ready_spied, &seeded, Refusal::BackendError);
    assert_malformed_refused("unreadable lifecycle", &ready_spied, &seeded);
    ready_spied.log.disarm_reads();
    assert!(ready_spied.log.read_faults() > faults_before, "the armed lifecycle read fault fired");
    let lifted = chunk_sync_write(
        &ready_spied.seam(),
        Route::Direct,
        Op::Insert,
        &candidate_row(&seeded.row, Some(TypedValue::Uuid(fresh_key(14)))),
    );
    assert!(lifted.is_ok(), "the same write is admitted once the read fault is disarmed: {lifted:?}");

    engine.disable().expect("disable the federation engine");
    drop(engine);
    drop(ready_spied);
    let reopened = ready.reopen();
    let reopened_spied = Spied::over(&reopened);
    assert_eq!(
        federation_state(&reopened_spied.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "the initialized record survives the reopen"
    );
    assert_refused("initialized and unbound after reopen", &reopened_spied, &seeded, Refusal::BackendUnavailable);
    assert_malformed_refused("initialized and unbound after reopen", &reopened_spied, &seeded);
    let mut reopened_engine = federation_engine();
    CorpusKitSync::enable(
        &mut reopened_engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&reopened_spied.storage),
    )
    .expect("the public enable runs on the reopened instance");
    assert_admitted("public re-enable after reopen", &reopened_spied, &seeded, 15);

    let intent = Estate::open("guarded-intent");
    let intent_spied = Spied::over(&intent);
    let seeded = seed_held_chunk(&intent_spied.storage);
    let mut probe = ProbeEngine { seen_during_enable: Arc::new(Mutex::new(None)), refuse: true };
    let refused = CorpusKitSync::enable(
        &mut probe,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&intent_spied.storage),
    );
    assert!(refused.is_err(), "the probe refuses to enable");
    assert_eq!(
        federation_state(&intent_spied.storage),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "the refused enable leaves the durable intent"
    );
    assert_refused("unresolved intent", &intent_spied, &seeded, Refusal::BackendUnavailable);
    assert_malformed_refused("unresolved intent", &intent_spied, &seeded);

    let corrupt = Estate::open("guarded-corrupt");
    let seeded = seed_held_chunk(&corrupt.storage);
    corrupt_lifecycle_row(&corrupt.storage);
    let corrupt_spied = Spied::over(&corrupt);
    assert!(
        CorpusSyncEngineStateStore::open_for_storage(&corrupt_spied.storage)
            .expect("open the engine state store")
            .state(CorpusSyncEngineKind::Federation)
            .is_err(),
        "precondition: the stored lifecycle is unreadable"
    );
    assert_refused("unreadable lifecycle row", &corrupt_spied, &seeded, Refusal::BackendUnavailable);
    assert_malformed_refused("unreadable lifecycle row", &corrupt_spied, &seeded);
}

/// S-295 item 2: each lifecycle refusal of the inbound seam is `BackendUnavailable`, as in Swift. A new
/// chunk sent by `insert_sync` and by `upsert_sync` under an unresolved intent, an initialized record
/// no public enable has bound after a reopen, and an unreadable lifecycle row is refused with
/// `BackendUnavailable` and writes no chunk row. Swift twin: lifecycleRefusalIsBackendUnavailable.
#[test]
fn lifecycle_refusal_is_backend_unavailable() {
    let _guard = shared_lock();

    let intent = Estate::open("refusal-intent");
    let intent_spied = Spied::over(&intent);
    let intent_seeded = seed_held_chunk(&intent_spied.storage);
    let mut probe = ProbeEngine { seen_during_enable: Arc::new(Mutex::new(None)), refuse: true };
    assert!(
        CorpusKitSync::enable(&mut probe, CorpusSyncEngineKind::Federation, CorpusKitSync::manifest(ZONE), Arc::clone(&intent_spied.storage))
            .is_err(),
        "the probe refuses to enable"
    );
    assert_eq!(
        federation_state(&intent_spied.storage),
        Some(CorpusSyncEngineInitializationState::InitializationIntent),
        "precondition: the refused enable leaves the durable intent"
    );

    let unbound = Estate::open("refusal-unbound");
    let unbound_seeded = seed_held_chunk(&unbound.storage);
    let mut engine = federation_engine();
    CorpusKitSync::enable(&mut engine, CorpusSyncEngineKind::Federation, CorpusKitSync::manifest(ZONE), Arc::clone(&unbound.storage))
        .expect("enable the federation engine");
    engine.disable().expect("disable the federation engine");
    drop(engine);
    let unbound = unbound.reopen();
    let unbound_spied = Spied::over(&unbound);
    assert_eq!(
        federation_state(&unbound_spied.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "precondition: the initialized record survives the reopen"
    );

    let corrupt = Estate::open("refusal-corrupt");
    let corrupt_seeded = seed_held_chunk(&corrupt.storage);
    corrupt_lifecycle_row(&corrupt.storage);
    let corrupt_spied = Spied::over(&corrupt);

    let cases = [
        ("unresolved intent", &intent_spied, &intent_seeded),
        ("initialized and unbound after reopen", &unbound_spied, &unbound_seeded),
        ("unreadable lifecycle row", &corrupt_spied, &corrupt_seeded),
    ];
    for (label, spied, seeded) in cases {
        for op in OPS {
            let key = fresh_key(0);
            let outcome = spied.write_without_trace(label, Route::Direct, op, &candidate_row(&seeded.row, Some(TypedValue::Uuid(key))));
            assert!(
                matches!(outcome, Err(StorageError::BackendUnavailable { .. })),
                "{label}: a new chunk by {op:?} is refused as BackendUnavailable: {outcome:?}"
            );
            assert!(
                chunk_rows(&spied.storage).iter().all(|values| values.get("id") != Some(&TypedValue::Uuid(key))),
                "{label}: the refused {op:?} writes no chunk row"
            );
        }
    }
}
