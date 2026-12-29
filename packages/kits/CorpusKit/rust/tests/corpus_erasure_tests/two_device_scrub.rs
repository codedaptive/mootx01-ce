// codechi:test rit
// Past 150 lines: the G1-G4 two-device cases of one rule: a held erasure scrubs every chunk of its source stamped before it, and both devices converge on its stamp.
use super::*;

// ── G1-G8, G10 ──────────────────────────────────────────────────────────────

/// G1: B holds S's chunks with text; A expunges S; B receives the `{id}` scrub updates and
/// then A's erasure row, and ends with every S chunk scrubbed and S's root NULL.
#[test]
fn g1_two_device_expunge_scrubs_receiver() {
    let _guard = shared_lock();
    let a = Device::open("g1-a");
    a.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("A ingests S");
    let shipped = a.chunk_rows(SOURCE_S);
    assert!(shipped.len() >= 2, "S must chunk into several chunks");

    let mut b = Device::open("g1-b");
    for row in &shipped {
        b.deliver_upsert("chunks", row.clone());
    }
    // Reopen B so its open-time recompute writes a root for S: the erasure must clear it.
    b = b.reopen();
    let received = b.chunk_rows(SOURCE_S);
    assert_eq!(received.len(), shipped.len(), "B holds every S chunk");
    assert!(received.iter().all(|r| !row_text(r).is_empty()), "B holds S's text before the erasure");
    assert!(!is_null(b.merkle_root(SOURCE_S).as_ref()), "B has a root for S before the erasure");

    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    for row in &shipped {
        b.deliver_upsert("chunks", id_only(row_id(row)));
    }
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));

    let after = b.chunk_rows(SOURCE_S);
    assert_eq!(after.len(), shipped.len());
    assert_scrubbed(&after, "G1 B after the erasure");
    assert_root_null(&b, SOURCE_S, "G1 B after the erasure");
}

/// G2: B holds the erasure (stamp E); a C-origin full chunk of S stamped before E arrives
/// through `upsert_sync` and is stored scrubbed, every other column as received.
#[test]
fn g2_late_pre_erasure_chunk_arrives_scrubbed_on_upsert() {
    let _guard = shared_lock();
    let (a, _) = a_ingests_and_expunges("g2-a");
    let b = Device::open("g2-b");
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    let e = b.erasure_stamp(SOURCE_S).expect("B holds the erasure");

    let stamp = hlc(e.physical_time - 1, 0, 7);
    let row = c_origin_chunk(SOURCE_S, "late pre-erasure text", stamp);
    let id = row_id(&row);
    b.deliver_upsert("chunks", row);

    let stored = b.chunk_row(id).expect("the late chunk is stored");
    assert_eq!(row_text(&stored), "");
    assert!(is_null(stored.get("content_hash")));
    assert_eq!(stored.get("source_id"), Some(&TypedValue::Text(SOURCE_S.into())));
    assert_eq!(row_stamp(&stored), stamp, "the stamp is stored as received");
}

/// G2 through `insert_sync`: the same late chunk is stored scrubbed.
#[test]
fn g2_late_pre_erasure_chunk_arrives_scrubbed_on_insert() {
    let _guard = shared_lock();
    let (a, _) = a_ingests_and_expunges("g2i-a");
    let b = Device::open("g2i-b");
    b.deliver_insert("corpus_erasures", a.erasure_row(SOURCE_S));
    let e = b.erasure_stamp(SOURCE_S).expect("B holds the erasure after insert_sync");

    // Equal to E is covered too (V2).
    let stamp = e;
    let row = c_origin_chunk(SOURCE_S, "late text at the erasure stamp", stamp);
    let id = row_id(&row);
    b.deliver_insert("chunks", row);

    let stored = b.chunk_row(id).expect("the late chunk is stored");
    assert_eq!(row_text(&stored), "");
    assert!(is_null(stored.get("content_hash")));
    assert_eq!(row_stamp(&stored), stamp);
}

/// G2b: B already holds the chunk scrubbed; the full pre-expunge row arrives again, through
/// `upsert_sync` and through `insert_sync`, and the chunk stays scrubbed (write-once).
#[test]
fn g2b_held_scrubbed_chunk_is_write_once() {
    let _guard = shared_lock();
    let a = Device::open("g2b-a");
    a.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("A ingests S");
    let shipped = a.chunk_rows(SOURCE_S);
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");

    let b = Device::open("g2b-b");
    for row in &shipped {
        b.deliver_upsert("chunks", row.clone());
    }
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    assert_scrubbed(&b.chunk_rows(SOURCE_S), "G2b B after the erasure");

    for row in &shipped {
        b.deliver_upsert("chunks", row.clone());
    }
    assert_scrubbed(&b.chunk_rows(SOURCE_S), "G2b B after a full row re-arrives by upsert_sync");
    for row in &shipped {
        b.deliver_insert("chunks", row.clone());
    }
    assert_scrubbed(&b.chunk_rows(SOURCE_S), "G2b B after a full row re-arrives by insert_sync");
}

/// SPEC § 13.4 chunks rule 3, S-218; twin: CorpusErasureSyncTests.g2bHeldScrubbedChunkIsWriteOnce.
#[test]
fn held_scrubbed_chunk_rejects_newer_full_row_without_change() {
    let _guard = shared_lock();
    let a = Device::open("held-newer-a");
    a.corpus.ingest("original chunk", SOURCE_S, T_INGEST).unwrap();
    let full = a.chunk_rows(SOURCE_S).into_iter().next().expect("original chunk");
    let id = row_id(&full);
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).unwrap();
    let b = Device::open("held-newer-b");
    b.deliver_upsert("chunks", full.clone());
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    let held = b.chunk_row(id).expect("scrubbed held row");
    assert_scrubbed(&[held.clone()], "held row");
    let e = b.erasure_stamp(SOURCE_S).unwrap();
    let above = hlc(e.physical_time + 1, 0, 7);
    let mut newer = full;
    newer.insert("hlc".into(), TypedValue::Hlc(above));
    newer.insert("physical_time".into(), TypedValue::Int(above.physical_time));
    newer.insert("logical_count".into(), TypedValue::Int(0));
    newer.insert("node_id".into(), TypedValue::Int(7));
    newer.insert("content_hash".into(), TypedValue::Blob(vec![0xEE; 32]));
    b.deliver_upsert("chunks", newer.clone());
    assert_eq!(b.chunk_row(id).unwrap(), held, "upsert must leave every column unchanged");
    b.deliver_insert("chunks", newer);
    assert_eq!(b.chunk_row(id).unwrap(), held, "insert must leave every column unchanged");
}

/// G3: a chunk of S stamped after E arrives and keeps its text and content hash.
#[test]
fn g3_post_erasure_chunk_keeps_content() {
    let _guard = shared_lock();
    let (a, _) = a_ingests_and_expunges("g3-a");
    let b = Device::open("g3-b");
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    let e = b.erasure_stamp(SOURCE_S).expect("B holds the erasure");

    let stamp = hlc(e.physical_time + 1, 0, 7);
    let row = c_origin_chunk(SOURCE_S, "post erasure text", stamp);
    let id = row_id(&row);
    b.deliver_upsert("chunks", row);

    let stored = b.chunk_row(id).expect("the new chunk is stored");
    assert_eq!(row_text(&stored), "post erasure text");
    assert_eq!(stored.get("content_hash"), Some(&TypedValue::Blob(vec![0x5A; 32])));
}

/// G4: A and B exchange their immutable erasure facts in both orders. Both facts
/// survive unchanged and both devices fold the same maximum.
#[test]
fn g4_concurrent_expunges_converge_on_max_stamp() {
    let _guard = shared_lock();
    // Order 1: both expunge locally, then exchange.
    {
        let a = Device::open("g4-a");
        let b = Device::open("g4-b");
        a.corpus.ingest(&multi_chunk_text("a"), SOURCE_S, T_INGEST).expect("A ingests S");
        b.corpus.ingest(&multi_chunk_text("b"), SOURCE_S, T_INGEST).expect("B ingests S");
        a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
        b.corpus.expunge(SOURCE_S, T_EXPUNGE + 500).expect("B expunges S");
        let stamp_a = a.erasure_stamp(SOURCE_S).expect("A's stamp");
        let stamp_b = b.erasure_stamp(SOURCE_S).expect("B's stamp");
        assert_ne!(stamp_a, stamp_b);
        let expected = stamp_a.max(stamp_b);

        let row_a = a.erasure_row(SOURCE_S);
        let row_b = b.erasure_row(SOURCE_S);
        b.deliver_upsert("corpus_erasures", row_a);
        a.deliver_upsert("corpus_erasures", row_b);

        for (name, device) in [("A", &a), ("B", &b)] {
            let rows = device.erasure_rows();
            assert_eq!(rows.len(), 2, "order 1: {name} holds both immutable facts");
            let stamps: BTreeSet<_> = rows.iter().map(row_stamp).collect();
            assert_eq!(stamps, BTreeSet::from([stamp_a, stamp_b]));
            for row in &rows { assert_eq!(row_id(row), erasure_uuid(SOURCE_S, row_stamp(row))); }
            assert_eq!(device.erasure_stamp(SOURCE_S), Some(expected), "order 1: {name} holds the max stamp");
        }
    }

    // Order 2: A's erasure reaches B before B's own (later) expunge, then B's reaches A.
    {
        let a = Device::open("g4-a2");
        let b = Device::open("g4-b2");
        a.corpus.ingest(&multi_chunk_text("a"), SOURCE_S, T_INGEST).expect("A ingests S");
        b.corpus.ingest(&multi_chunk_text("b"), SOURCE_S, T_INGEST).expect("B ingests S");
        a.corpus.expunge(SOURCE_S, T_EXPUNGE + 500).expect("A expunges S");
        b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
        b.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("B expunges S over a held erasure");
        a.deliver_upsert("corpus_erasures", b.erasure_row(SOURCE_S));

        let stamp_a = a.erasure_stamp(SOURCE_S).expect("A's stamp");
        let stamp_b = b.erasure_stamp(SOURCE_S).expect("B's stamp");
        assert_eq!(stamp_a, stamp_b, "order 2: A and B converge");
        assert!(stamp_a.physical_time >= T_EXPUNGE + 500, "order 2: the stored stamp is the max, {stamp_a:?}");
        for (name, device) in [("A", &a), ("B", &b)] {
            let rows = device.erasure_rows();
            assert_eq!(rows.len(), 2, "order 2: {name} holds both immutable facts");
            for row in &rows { assert_eq!(row_id(row), erasure_uuid(SOURCE_S, row_stamp(row))); }
        }
    }
}
