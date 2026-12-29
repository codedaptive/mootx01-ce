// codechi:test rit
// Past 150 lines: the S-248, S-249, S-250 and S-256 cases over the real Federation transport, nine short two-device tests of one erasure-delivery contract.
use super::*;

/// S-249 and S-256 over the real Federation engine: A ingests, expunges and syncs; A re-adds the
/// identical text and syncs again. B must hold the re-added text under the new identity.
#[test]
fn transport_repeated_erasure_and_re_add_reaches_the_receiver() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-repeat-a", &relay);
    let mut b = peer("transport-repeat-b", &relay);
    pair(&mut a, &mut b);

    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    assert!(wait_for_more(&a.device, "chunks", 0), "A queued the first chunk");
    sync(&mut a, &mut b);

    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    assert!(wait_for_more(&a.device, "corpus_erasures", 0), "A queued the erasure");
    sync(&mut a, &mut b);
    assert!(b.device.texted_rows(SOURCE_S).is_empty(), "B scrubbed the erased chunk");

    let chunks_before = queued(&a.device, "chunks");
    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");
    assert!(wait_for_more(&a.device, "chunks", chunks_before), "A queued the re-added chunk under a new identity");
    sync(&mut a, &mut b);

    let received = b.device.texted_rows(SOURCE_S);
    assert_eq!(received.len(), 1, "B holds the re-added text (S-249 item 2)");
    assert_eq!(row_text(&received[0]), TEXT_X, "B holds the re-added text, not a scrub");
}

/// S-250 over the real Federation engine: two devices erase the same source before they meet.
/// Each must end holding both erasure facts, and both fold the same frontier, the later one.
#[test]
fn transport_concurrent_first_erasures_fold_on_both_devices() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-concurrent-a", &relay);
    let mut b = peer("transport-concurrent-b", &relay);
    pair(&mut a, &mut b);

    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    b.device.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("B expunges S");
    assert!(wait_for_more(&a.device, "corpus_erasures", 0), "A queued its erasure");
    assert!(wait_for_more(&b.device, "corpus_erasures", 0), "B queued its erasure");
    sync(&mut a, &mut b);
    sync(&mut b, &mut a);

    assert_eq!(a.device.erasure_rows(SOURCE_S).len(), 2, "A holds both erasure facts (S-250 item 1)");
    assert_eq!(b.device.erasure_rows(SOURCE_S).len(), 2, "B holds both erasure facts (S-250 item 1)");
    let frontier = b.device.erasure_stamp(SOURCE_S);
    assert_eq!(a.device.erasure_stamp(SOURCE_S), frontier, "both devices fold the same frontier");
    assert_eq!(frontier.map(|stamp| stamp.physical_time), Some(T_EXPUNGE_2), "the frontier is the later erasure");
}

/// S-249 item 3: a re-add after a reopen keeps the scrubbed old row and takes the frontier-named
/// identity, so the reopen does not forget the erasure.
#[test]
fn s249_re_add_after_reopen_keeps_the_scrubbed_row_and_takes_a_new_identity() {
    let _guard = shared_lock();
    let a = Device::open("s249-reopen");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    let original = a.chunk_ids(SOURCE_S);
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    let frontier = a.erasure_stamp(SOURCE_S).expect("S is erased");
    let a = a.reopen();
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X after the reopen");

    let scrubbed = a.chunk_rows(SOURCE_S).iter().filter(|row| row_text(row).is_empty()).count();
    assert_eq!(scrubbed, 1, "the old row stays scrubbed across the reopen");
    let live = a.texted_rows(SOURCE_S);
    assert_eq!(live.len(), 1, "one live row holds the re-added text after the reopen");
    assert_eq!(row_id(&live[0]), frontier_chunk_id(SOURCE_S, TEXT_X, frontier), "the re-add is frontier-named");
    assert!(!original.contains(&row_id(&live[0])), "the re-add is not the original identity");
}

/// S-256 item 4 with S-249 item 3: the re-add takes a new key, and that key is not fenced, so the
/// re-added chunk stays syncable.
/// No Swift twin by name: covered by `initializedEngineFenceExactCoveredUnaffectedAndNewReAddKeys`.
#[test]
fn s256_re_add_takes_a_new_key_that_is_not_fenced() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let device = Device::open("s256-new-key");
    let _engine = enabled_engine(&device, &relay);
    device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest S");
    let old_key = *device.chunk_ids(SOURCE_S).first().expect("S holds a chunk");
    device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S");
    device.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("re-add the identical text");

    let live: Vec<Uuid> = device.texted_rows(SOURCE_S).iter().map(row_id).collect();
    assert_eq!(live.len(), 1, "one live row holds the re-added text");
    assert_ne!(live[0], old_key, "the re-add takes a new key (S-249 item 3)");
    assert_eq!(newly_fenced(&device, "chunks", &live), 1, "the new key is not fenced (S-256 item 4)");
}

/// S-250 over the real Federation engine: the later erasure reaches B before the earlier one. B
/// must hold both facts and fold to the later frontier in either arrival order.
#[test]
fn transport_erasure_delivery_reversed_folds_to_the_maximum() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-reversed-a", &relay);
    let mut b = peer("transport-reversed-b", &relay);
    let mut c = peer("transport-reversed-c", &relay);
    pair(&mut a, &mut b);
    pair(&mut c, &mut b);

    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    c.device.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("C expunges S");
    assert!(wait_for_more(&a.device, "corpus_erasures", 0), "A queued its erasure");
    assert!(wait_for_more(&c.device, "corpus_erasures", 0), "C queued its erasure");
    sync(&mut c, &mut b);
    sync(&mut a, &mut b);

    assert_eq!(b.device.erasure_rows(SOURCE_S).len(), 2, "B holds both erasure facts in either order");
    assert_eq!(
        b.device.erasure_stamp(SOURCE_S).map(|stamp| stamp.physical_time),
        Some(T_EXPUNGE_2),
        "B folds to the later frontier"
    );
}

/// guard_: a duplicate delivery of one erasure over the real Federation engine is a no-op. A
/// re-enqueues the identical erasure record through the public `enqueue`, so the second push carries
/// a second envelope for the same fact, not an empty outbox. B still holds one fact at A's stamp.
#[test]
fn transport_erasure_delivery_duplicate_is_a_no_op() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-duplicate-a", &relay);
    let mut b = peer("transport-duplicate-b", &relay);
    pair(&mut a, &mut b);

    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    assert!(wait_for_more(&a.device, "corpus_erasures", 0), "A queued its erasure");
    sync(&mut a, &mut b);
    let fact = erasure_record_of(&a.device, SOURCE_S);
    a.engine.enqueue(fact).expect("A re-enqueues the same erasure fact");
    sync(&mut a, &mut b);

    assert_eq!(b.device.erasure_rows(SOURCE_S).len(), 1, "a duplicate delivery adds no fact");
    assert_eq!(
        b.device.erasure_stamp(SOURCE_S).map(|stamp| stamp.physical_time),
        Some(T_EXPUNGE),
        "B keeps A's stamp"
    );
}

/// S248: an inbound terminal fact (the e6 packed maximum) is kept at its stamp, and the chunk it
/// covers is scrubbed on arrival.
// The terminal fact uses its own source/stamp key, so admission and the terminal clock
// behavior are checked independently of malformed-key refusal.
#[test]
fn s248_inbound_terminal_fact_is_kept_and_scrubs() {
    let _guard = shared_lock();
    let (key, stamp, source) = terminal_fact();
    let receiver = Device::open("s248-kept");
    receiver.corpus.ingest(TEXT_X, source, T_INGEST).expect("B ingests S before the terminal fact");
    assert_eq!(receiver.texted_rows(source).len(), 1, "precondition: S holds one live chunk");

    let delivered = receiver.deliver("corpus_erasures", erasure_values(key, source, stamp));
    assert!(delivered.is_ok(), "the terminal fact is accepted at its own stamp (S-248): {delivered:?}");
    assert_eq!(receiver.erasure_stamp(source), Some(stamp), "the terminal fact is kept at its stamp");
    assert!(receiver.texted_rows(source).is_empty(), "the covered chunk is scrubbed of its text");
    for row in receiver.chunk_rows(source) {
        assert!(
            matches!(row.get("content_hash"), None | Some(TypedValue::Null)),
            "the scrubbed chunk {} keeps no content hash",
            row_id(&row)
        );
    }
}

/// S248: after the terminal fact, an allocation for an unrelated source refuses with
/// CounterExhausted, and the refusal survives a reopen. No admission, clamp or reset is added.
// Check successful admission before checking persistent allocation refusal.
#[test]
fn s248_inbound_terminal_fact_refuses_unrelated_allocation_and_reopen_keeps_it() {
    let _guard = shared_lock();
    let (key, stamp, source) = terminal_fact();
    let receiver = Device::open("s248-refuse");
    let delivered = receiver.deliver("corpus_erasures", erasure_values(key, source, stamp));
    assert!(delivered.is_ok(), "the terminal fact is accepted at its own stamp (S-248): {delivered:?}");

    let refused = receiver.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_LATER);
    assert!(matches!(refused, Err(CorpusKitError::CounterExhausted)), "an unrelated source refuses: {refused:?}");
    let receiver = receiver.reopen();
    let refused_again = receiver.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_LATER);
    assert!(
        matches!(refused_again, Err(CorpusKitError::CounterExhausted)),
        "the refusal survives a reopen: {refused_again:?}"
    );
}

/// S248 boundary (Swift `s248InboundBoundaryBelowMaximumStaysUsable`): the shared fixture's e7 row
/// is the packed stamp one logical step below the maximum. Its key is the literal the Swift writer
/// pinned in the fixture. This port reads that row and asserts the literal; it does not recompute it.
/// A terminal-physical fact one logical step below the packed maximum leaves the clock usable: the
/// next allocation (logical 65535) succeeds.
// The accepted fact leaves exactly one logical step in the packed domain.
#[test]
fn s248_inbound_boundary_below_maximum_stays_usable() {
    let _guard = shared_lock();
    let fixture = identity_fixture();
    let vector = fixture_vector(&fixture, "erasure_vectors", "e7_packed_boundary_stamp");
    let key = vector_uuid(vector);
    let below = vector_stamp(vector);
    assert_eq!(key.to_string(), "6dc95a60-f5af-595d-b2f2-8dbc79c415d2", "the fixture key is the pinned literal");
    assert_eq!(below, HLC::new(i64::MAX, 65534, i32::MAX), "the fixture stamp is one logical step below the maximum");
    let receiver = Device::open("s248-boundary");
    let delivered = receiver.deliver("corpus_erasures", erasure_values(key, SOURCE_S, below));
    assert!(delivered.is_ok(), "the 65534 fact is accepted at its own stamp (S-248): {delivered:?}");
    assert_eq!(receiver.erasure_stamp(SOURCE_S), Some(below), "the 65534 fact is kept at its stamp");

    receiver
        .corpus
        .ingest(TEXT_T_PADDED, SOURCE_T, T_LATER)
        .expect("the next allocation, at logical 65535, is usable below the packed maximum");
    assert_eq!(receiver.texted_rows(SOURCE_T).len(), 1, "the unrelated source is ingested after the boundary");
}
