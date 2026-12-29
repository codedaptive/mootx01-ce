// codechi:test rit
use super::*;

// ── Real Federation transport: late chunk and third device ──────────────────

/// S-251 and S-249 over the real Federation engine: C writes a chunk after E1 and before E2, and
/// holds E1 as its only frontier. C's push reaches B only after B has received E2 from A. The
/// late chunk is covered by E2 and is stored scrubbed. A's re-add after E2 stays live, and the
/// unaffected source T is unchanged.
#[test]
fn transport_intermediate_late_chunk_is_covered_by_the_later_frontier() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-late-a", &relay);
    let mut b = peer("transport-late-b", &relay);
    let mut c = peer("transport-late-c", &relay);
    pair(&mut a, &mut b);
    pair(&mut a, &mut c);
    pair(&mut c, &mut b);

    a.device.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("A ingests the unaffected source T");
    assert!(wait_for_more(&a.device, "chunks", 0), "A queued the unaffected chunk");
    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S at E1");
    assert!(wait_for_more(&a.device, "corpus_erasures", 0), "A queued E1");
    a.engine.push().expect("A pushes T and E1");
    CorpusKitSync::pull(&mut c.engine, &c.device.corpus).expect("C pulls T and E1");
    let e1 = c.device.erasure_stamp(SOURCE_S).expect("precondition: C holds E1");
    assert_eq!(e1.physical_time, T_EXPUNGE, "precondition: C's only frontier is E1");

    c.device.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("C writes the intermediate chunk");
    let intermediate = c.device.texted_rows(SOURCE_S);
    assert_eq!(intermediate.len(), 1, "C holds the intermediate chunk");
    assert_eq!(
        row_id(&intermediate[0]),
        frontier_chunk_id(SOURCE_S, TEXT_X, e1),
        "C names the intermediate chunk by its only frontier, E1 (S-249 item 2)"
    );
    let late_id = row_id(&intermediate[0]);
    assert!(wait_for_more(&c.device, "chunks", 0), "C queued the intermediate chunk");

    let erasures_before = queued(&a.device, "corpus_erasures");
    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("A expunges S at E2");
    assert!(wait_for_more(&a.device, "corpus_erasures", erasures_before), "A queued E2");
    a.engine.push().expect("A pushes E2");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls E1 and E2");
    let e2 = a.device.erasure_stamp(SOURCE_S).expect("A holds the E2 frontier");
    assert_eq!(b.device.erasure_stamp(SOURCE_S), Some(e2), "precondition: B has received E2 from A");

    c.engine.push().expect("C pushes the intermediate chunk after B holds E2");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls the intermediate chunk");
    let stored: Vec<Row> = b.device.chunk_rows(SOURCE_S).into_iter().filter(|row| row_id(row) == late_id).collect();
    assert_eq!(stored.len(), 1, "B stores the intermediate chunk by its identity");
    assert_eq!(row_text(&stored[0]), "", "the intermediate chunk is covered by E2 and stored scrubbed");
    assert!(
        matches!(stored[0].get("content_hash"), None | Some(TypedValue::Null)),
        "the scrubbed intermediate chunk keeps no content hash"
    );

    let chunks_before = queued(&a.device, "chunks");
    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_LATER).expect("A re-adds X after E2");
    assert!(wait_for_more(&a.device, "chunks", chunks_before), "A queued the re-add after E2");
    a.engine.push().expect("A pushes the re-add");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls the re-add");
    let live = b.device.texted_rows(SOURCE_S);
    assert_eq!(live.len(), 1, "the re-add after E2 is live on B");
    assert_eq!(row_id(&live[0]), frontier_chunk_id(SOURCE_S, TEXT_X, e2), "the re-add is named by the E2 frontier");

    let unaffected = b.device.texted_rows(SOURCE_T);
    assert_eq!(unaffected.len(), 1, "the unaffected source T is unchanged on B");
    assert_eq!(row_text(&unaffected[0]), TEXT_T_PADDED, "T keeps its text");
}

/// S-249, S-250 and S-251 over the real Federation engine: A runs two erase and re-add cycles,
/// and B pulls after each push. C is paired with A but pulls only at the end, so it receives every
/// original fact from its own inbox. C must hold both immutable erasure facts, the same maximum
/// frontier as B, and the same live re-add with the coverage the later frontier gives.
#[test]
fn transport_third_device_converges_on_all_immutable_facts() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut a = peer("transport-third-a", &relay);
    let mut b = peer("transport-third-b", &relay);
    let mut c = peer("transport-third-c", &relay);
    pair(&mut a, &mut b);
    pair(&mut a, &mut c);

    let chunks = queued(&a.device, "chunks");
    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    assert!(wait_for_more(&a.device, "chunks", chunks), "A queued the first chunk");
    a.engine.push().expect("A pushes the first chunk");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls the first chunk");

    let erasures = queued(&a.device, "corpus_erasures");
    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S at E1");
    assert!(wait_for_more(&a.device, "corpus_erasures", erasures), "A queued E1");
    a.engine.push().expect("A pushes E1");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls E1");

    let chunks = queued(&a.device, "chunks");
    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-adds X after E1");
    assert!(wait_for_more(&a.device, "chunks", chunks), "A queued the first re-add");
    a.engine.push().expect("A pushes the first re-add");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls the first re-add");

    let erasures = queued(&a.device, "corpus_erasures");
    a.device.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("A expunges S at E2");
    assert!(wait_for_more(&a.device, "corpus_erasures", erasures), "A queued E2");
    a.engine.push().expect("A pushes E2");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls E2");

    let chunks = queued(&a.device, "chunks");
    a.device.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST_2).expect("A re-adds X after E2");
    assert!(wait_for_more(&a.device, "chunks", chunks), "A queued the second re-add");
    a.engine.push().expect("A pushes the second re-add");
    CorpusKitSync::pull(&mut b.engine, &b.device.corpus).expect("B pulls the second re-add");

    CorpusKitSync::pull(&mut c.engine, &c.device.corpus).expect("C pulls its inbox, every original fact, last");
    let frontier = a.device.erasure_stamp(SOURCE_S).expect("A holds the frontier");
    assert_eq!(frontier.physical_time, T_EXPUNGE_2, "the frontier is the later erasure");
    for (name, device) in [("B", &b.device), ("C", &c.device)] {
        assert_eq!(device.erasure_rows(SOURCE_S).len(), 2, "{name} holds both immutable erasure facts");
        assert_eq!(device.erasure_stamp(SOURCE_S), Some(frontier), "{name} folds to the same maximum");
        let live = device.texted_rows(SOURCE_S);
        assert_eq!(live.len(), 1, "{name} holds exactly one live re-add");
        assert_eq!(
            row_id(&live[0]),
            frontier_chunk_id(SOURCE_S, TEXT_X, frontier),
            "{name} names the live re-add by the maximum frontier"
        );
    }
}
