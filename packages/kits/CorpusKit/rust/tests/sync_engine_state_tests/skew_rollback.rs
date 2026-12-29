// codechi:test rit
use super::*;

/// S-259 drop failure: a failed pending-skew drop fails the erasure and rolls its transaction back.
/// Two attempts are faulted, the local expunge and a direct receive; each fires the injected delete
/// and leaves every durable table as it was. A caller transaction then receives validly, with no
/// fault armed: inside it the covered entries and the outbox change are already retired while the
/// newer entry stays queued, and its own abort restores every durable table. With the fault cleared,
/// the direct seam receive completes: the covered chunk is scrubbed, its pending and outbox entries
/// are dropped, and its key is fenced. The newer chunk keeps its text and pending entry.
/// Rollback compares the six durable tables only; the in-memory chunk clock is not asserted.
#[test]
fn pending_skew_drop_failure_rolls_back_erasure() {
    let _guard = shared_lock();
    let estate = Estate::open("pending-drop-failure");
    let peer_estate = Estate::open("pending-drop-failure-peer");
    let log = Arc::new(WriteLog::default());
    let storage = faulting(&estate.storage, &log);
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    let bundles = BundleStore::open(Arc::clone(&storage)).expect("open the bundle store");
    let old = Chunk::content_addressed(SOURCE_S, 0, TEXT_S.len(), TEXT_S, HLC::new(1_000_000, 0, 1), BTreeMap::new());
    let newer = Chunk::content_addressed(SOURCE_S, 1, TEXT_LIVE.len(), TEXT_LIVE, HLC::new(3_000_000, 0, 1), BTreeMap::new());
    let (old_id, newer_id) = (old.id, newer.id);
    bundles.insert(&[old, newer], T_INGEST).expect("insert the old and the newer chunk");

    let (mut receiver, mut peer) = composition_receiver_and_peer(&storage, &peer_estate.storage);
    receiver
        .enqueue(held_record(CHUNK_TABLE, old_id, SOURCE_S, HLC::new(1_000_000, 0, 1), 2))
        .expect("the receiver queues a local change to the old chunk");
    deliver(
        &mut peer,
        &mut receiver,
        vec![held_record(CHUNK_TABLE, old_id, SOURCE_S, HELD_LOW, 3), held_record(CHUNK_TABLE, newer_id, SOURCE_S, HELD_HIGH, 3)],
    );
    assert_eq!(held_skew_count(&storage), 2, "both schema-3 versions are held");
    receiver.disable().expect("disable the receiver");
    assert_eq!(outbox_count(&storage), 1, "the queued change for the old chunk is outbound");
    let before = durable_snapshot(&storage);

    let seen = log.faults();
    log.arm(SKEW_TABLE);
    let local = corpus.expunge(SOURCE_S, T_EXPUNGE);
    log.disarm();
    assert!(log.faults() > seen, "the injected pending-skew delete fires inside the expunge");
    assert!(matches!(&local, Err(CorpusKitError::StoreUnavailable(message)) if message.starts_with("expunge retire chunk keys: ")), "a failed drop fails the expunge: {local:?}");
    assert_eq!(durable_snapshot(&storage), before, "the failed expunge leaves every durable table as it was");

    let seam = CorpusInboundSyncStorage::new(Arc::clone(&storage));
    let frontier = HLC::new(2_000_000, 0, 1);
    let erasure = erasure_row(SOURCE_S, frontier);
    let seen = log.faults();
    log.arm(SKEW_TABLE);
    let received = seam.row_store().upsert_sync(ERASURE_TABLE, erasure.clone(), &["id".to_string()]).map(|_| ());
    log.disarm();
    assert!(log.faults() > seen, "the injected pending-skew delete fires inside the direct receive");
    assert!(received.is_err(), "a failed drop fails the direct receive: {received:?}");
    assert_eq!(durable_snapshot(&storage), before, "the failed receive leaves every durable table as it was");

    let mut inside: Option<(BTreeSet<(String, String)>, usize)> = None;
    let mut reached_abort = false;
    let aborted = seam.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().upsert_sync(ERASURE_TABLE, erasure.clone(), &["id".to_string()])?;
        let outbox = txn.row_store().count(OUTBOX_TABLE, None)?;
        inside = Some((held_pairs(txn.row_store().as_ref()), outbox));
        reached_abort = true;
        Err(StorageError::BackendError { underlying: CALLER_ABORT.to_string() })
    });
    assert!(reached_abort, "the caller's block reached its own abort, not an earlier helper failure");
    assert_eq!(
        inside,
        Some((BTreeSet::from([(CHUNK_TABLE.to_string(), newer_id.to_string())]), 0)),
        "inside the caller's transaction the valid receive has already retired the covered entries and the outbox change, and the newer entry stays queued"
    );
    assert!(
        matches!(&aborted, Err(StorageError::BackendError { underlying }) if underlying.as_str() == CALLER_ABORT),
        "the caller's abort returns its own backend error with its exact reason: {aborted:?}"
    );
    assert_eq!(durable_snapshot(&storage), before, "the caller's abort restores every durable table, the outbox and the queue included");

    let completed = seam.row_store().upsert_sync(ERASURE_TABLE, erasure, &["id".to_string()]).map(|_| ());
    assert!(completed.is_ok(), "with the fault cleared the receive completes: {completed:?}");
    assert_eq!(
        held_pairs(storage.row_store().as_ref()),
        BTreeSet::from([(CHUNK_TABLE.to_string(), newer_id.to_string())]),
        "the covered entry is retired and the newer entry stays queued"
    );
    assert_eq!(outbox_count(&storage), 0, "the covered chunk's queued change is dropped");
    assert_eq!(fence_count(&storage, CHUNK_TABLE), 1, "only the covered key is fenced");
    assert_eq!(texted_chunk_ids(&storage, SOURCE_S), vec![newer_id], "the covered chunk is scrubbed and the newer chunk keeps its text");
    assert_eq!(
        CorpusErasureStore::new(Arc::clone(&storage)).erasure_stamp(SOURCE_S).expect("read the erasure stamp"),
        Some(frontier),
        "the completed receive stores its frontier"
    );
}
