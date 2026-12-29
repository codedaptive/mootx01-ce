// codechi:test rit
use super::*;

/// S-259 retirement from a held queue: one expunge retires every held version of the covered
/// `chunks` keys in both stored spellings, and fences them. The 450 covered keys split into a
/// 449-key batch and a one-key batch: the outbox and pending-skew tables each see a 899-bind
/// delete then a 3-bind delete. The fence is checked by its final row count.
/// The unrelated `chunks` key, the `corpus_erasures` record under a covered key, and a key queued
/// after the erasure all stay queued. The receiver is disabled at expunge: the record decides.
#[test]
fn covered_pending_skew_retires_with_erasure() {
    let _guard = shared_lock();
    let estate = Estate::open("covered-pending");
    let peer_estate = Estate::open("covered-pending-peer");
    let log = Arc::new(WriteLog::default());
    let storage = faulting(&estate.storage, &log);
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    let bundles = BundleStore::open(Arc::clone(&storage)).expect("open the bundle store");

    let covered: Vec<Chunk> = (0..COVERED_KEYS)
        .map(|n| {
            let text = format!("zebrafish note {n:03} kept for the record.");
            Chunk::content_addressed(SOURCE_S, n, text.len(), text, HLC::new(1_000_000 + n as i64, 0, 1), BTreeMap::new())
        })
        .collect();
    let keys: Vec<Uuid> = covered.iter().map(|chunk| chunk.id).collect();
    bundles.insert(&covered, T_INGEST).expect("insert the covered chunks");
    let other = Chunk::content_addressed(SOURCE_T, 0, TEXT_T.len(), TEXT_T, HLC::new(1_000_000, 0, 1), BTreeMap::new());
    let other_id = other.id;
    bundles.insert(&[other], T_INGEST).expect("insert the unrelated chunk");

    let (mut receiver, mut peer) = composition_receiver_and_peer(&storage, &peer_estate.storage);
    receiver
        .enqueue(held_record(CHUNK_TABLE, keys[0], SOURCE_S, HLC::new(1_000_000, 0, 1), 2))
        .expect("the receiver queues a local change to a covered key");

    let mut first: Vec<SyncRecord> = keys.iter().map(|key| held_record(CHUNK_TABLE, *key, SOURCE_S, HELD_LOW, 3)).collect();
    first.push(held_record(CHUNK_TABLE, other_id, SOURCE_T, HELD_LOW, 3));
    first.push(held_record(ERASURE_TABLE, keys[5], SOURCE_S, HELD_LOW, 3));
    // One bulk-write bracket on each estate around the first cycle's 452 single-entry commits
    // (the peer's outbox appends, the receiver's held entries), so no WAL checkpoint runs per commit.
    let mut first = Some(first);
    peer_estate
        .storage
        .with_bulk_writes(&mut || {
            storage.with_bulk_writes(&mut || {
                deliver(&mut peer, &mut receiver, first.take().expect("the first cycle is delivered once"));
                Ok(())
            })
        })
        .expect("deliver the first cycle inside the bulk-write brackets");
    assert_eq!(held_skew_count(&storage), COVERED_KEYS + 2, "the first cycle holds every covered key, the unrelated key and the erasure-table record");
    deliver(
        &mut peer,
        &mut receiver,
        vec![held_record(CHUNK_TABLE, keys[0], SOURCE_S, HELD_HIGH, 3), held_record(CHUNK_TABLE, keys[1], SOURCE_S, HELD_HIGH, 3)],
    );
    assert_eq!(held_skew_count(&storage), COVERED_KEYS + 4, "a later HLC for a covered key is a second held entry");

    let lower = keys[0].to_string();
    let upper = lower.to_uppercase();
    let held = skew_rows(&storage, CHUNK_TABLE, &lower);
    assert_eq!(held.len(), 2, "two held versions of the first covered key");
    let entry = match held[0].get("id") {
        Some(TypedValue::Uuid(id)) => *id,
        unexpected => panic!("a held entry has a uuid id, got {unexpected:?}"),
    };
    // The public engine holds lower-case keys. Change only row_key's case to exercise the
    // Swift spelling too, leaving the owner-generated entry id, payload, HLC and schema intact.
    let renamed = storage
        .row_store()
        .update(
            SKEW_TABLE,
            BTreeMap::from([("row_key".to_string(), TypedValue::Text(upper.clone()))]),
            &StoragePredicate::Eq(Column::new(SKEW_TABLE, "id"), TypedValue::Uuid(entry)),
        )
        .expect("re-key one held entry to the upper-case spelling");
    assert_eq!(renamed, 1, "one held entry is re-keyed");
    assert_eq!(skew_rows(&storage, CHUNK_TABLE, &lower).len(), 1, "one held version stays lower-case");
    assert_eq!(skew_rows(&storage, CHUNK_TABLE, &upper).len(), 1, "one held version is stored upper-case");

    receiver.disable().expect("disable the composition-initialized receiver");
    assert_eq!(outbox_count(&storage), 1, "the receiver's queued change for a covered key is outbound before the expunge");
    log.take_deletes();
    corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S with the covered keys held");
    let deletes = log.take_deletes();
    assert_eq!(binds_on(&deletes, OUTBOX_TABLE), vec![899, 3], "the outbox drop runs as a 449-key batch, then the last key");
    assert_eq!(binds_on(&deletes, SKEW_TABLE), vec![899, 3], "the pending-skew drop runs as the same two batches");

    assert_eq!(outbox_count(&storage), 0, "the expunge drops the queued change for the covered key");
    assert_eq!(fence_count(&storage, CHUNK_TABLE), COVERED_KEYS, "every covered key is fenced at expunge");
    assert_eq!(
        held_pairs(storage.row_store().as_ref()),
        BTreeSet::from([(CHUNK_TABLE.to_string(), other_id.to_string()), (ERASURE_TABLE.to_string(), keys[5].to_string())]),
        "every covered chunk entry is retired; the unrelated and the erasure-table entries stay"
    );
    assert!(texted_chunk_ids(&storage, SOURCE_S).is_empty(), "every covered chunk is scrubbed");
    assert_eq!(texted_chunk_ids(&storage, SOURCE_T), vec![other_id], "the unrelated source keeps its text");

    let fresh = Chunk::content_addressed(SOURCE_S, 0, TEXT_LIVE.len(), TEXT_LIVE, HLC::new(3_000_000, 0, 1), BTreeMap::new());
    let fresh_id = fresh.id;
    bundles.insert(&[fresh], T_LATER).expect("insert a chunk newer than the erasure");
    CorpusKitSync::enable(&mut receiver, CorpusSyncEngineKind::Federation, CorpusKitSync::manifest(ZONE), Arc::clone(&storage))
        .expect("re-enable the initialized receiver");
    deliver(&mut peer, &mut receiver, vec![held_record(CHUNK_TABLE, fresh_id, SOURCE_S, HELD_HIGH, 3)]);
    assert_eq!(held_skew_count(&storage), 3, "the newer key is held after the erasure");
    assert!(held_pairs(storage.row_store().as_ref()).contains(&(CHUNK_TABLE.to_string(), fresh_id.to_string())), "the newer key's entry stays queued");
    assert_eq!(texted_chunk_ids(&storage, SOURCE_S), vec![fresh_id], "the chunk outside the erasure stays live");
    receiver.disable().expect("disable the receiver again");
}
