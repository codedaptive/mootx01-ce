// codechi:test rit
use super::*;

/// C3: an inbound erasure at or below the held stamp rewrites nothing, and the bounded scrub
/// still runs with the STORED stamp. A device that received only the erasure holds a
/// `corpus_metadata` row for the source with a NULL root.
#[test]
fn c3_lower_inbound_erasure_scrubs_with_the_stored_stamp() {
    let _guard = shared_lock();
    let b = Device::open("c3-lower");
    let held = hlc(T_REINGEST, 0, 2);
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, held));
    assert_eq!(b.merkle_root(SOURCE_S), Some(TypedValue::Null), "an erasure-only device holds a NULL root row");

    // A chunk written locally (not through the seam), stamped between the incoming and the
    // held stamps: only the stored stamp covers it.
    let between = hlc(T_EXPUNGE, 0, 2);
    let row = c_origin_chunk(SOURCE_S, "written past the seam", between);
    let id = row_id(&row);
    b.storage.row_store().insert("chunks", row).expect("local chunk write");
    let lower = hlc(T_INGEST, 0, 2);
    for (name, stamp) in [("lower", lower), ("equal", held)] {
        b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, stamp));
        assert_eq!(b.erasure_stamp(SOURCE_S), Some(held), "{name}: the held stamp stays");
    }
    let stored = b.chunk_row(id).expect("chunk held");
    assert_eq!(row_text(&stored), "", "the scrub ran with the stored stamp");
    assert!(is_null(stored.get("content_hash")));
    assert_eq!(b.merkle_root(SOURCE_S), Some(TypedValue::Null));
}

/// G8: on A, `expunge(S, now)` scrubs text and content hash, clears S's root, writes the
/// erasure row at the minted stamp, and stamps `removed_at` with `now`. After a reopen the
/// root is still NULL.
#[test]
fn g8_local_expunge_writes_fields_and_erasure_row() {
    let _guard = shared_lock();
    let (a, shipped) = a_ingests_and_expunges("g8-a");

    assert_scrubbed(&a.chunk_rows(SOURCE_S), "G8 A after expunge");
    assert_root_null(&a, SOURCE_S, "G8 A after expunge");

    let rows = a.erasure_rows();
    assert_eq!(rows.len(), 1, "one erasure row");
    let row = &rows[0];
    assert_eq!(row_id(row), erasure_uuid(SOURCE_S, row_stamp(row)));
    assert_eq!(row.get("source_id"), Some(&TypedValue::Text(SOURCE_S.into())));
    let minted = row_stamp(row);
    assert_eq!(minted.physical_time, T_EXPUNGE, "the stamp is minted from the chunk clock at now");
    assert!(shipped.iter().all(|c| row_stamp(c) <= minted), "the minted stamp covers every S chunk");
    assert_eq!(a.erasure_stamp(SOURCE_S), Some(minted), "erasure_stamp reads the stored stamp");

    assert_eq!(a.removed_at(SOURCE_S), Some(TypedValue::Timestamp(T_EXPUNGE)), "removed_at takes now");

    let a = a.reopen();
    assert_root_null(&a, SOURCE_S, "G8 A after reopen");
    assert_scrubbed(&a.chunk_rows(SOURCE_S), "G8 A after reopen");
}

/// G14 (§ 10 R1): B receives S's chunks stamped ahead of B's own chunk clock, then expunges S
/// at an earlier instant. The erasure stamp still dominates every S chunk B holds, so B's
/// local scrub clears them all (text, content hash, root), and B's erasure, delivered to A,
/// scrubs A's copies of the same chunks.
#[test]
fn g14_expunge_dominates_held_peer_chunks() {
    let _guard = shared_lock();
    let a = Device::open("g14-a");
    let b = Device::open("g14-b");
    // The reviewer's repro: three chunks at (12000000, 0..2, 1), far ahead of T_EXPUNGE.
    let ahead = 12_000_000;
    assert!(ahead > T_EXPUNGE);
    let rows: Vec<_> =
        (0..3).map(|logical| c_origin_chunk(SOURCE_S, &format!("peer text {logical}"), hlc(ahead, logical, 1))).collect();
    for row in &rows {
        a.deliver_upsert("chunks", row.clone());
        b.deliver_upsert("chunks", row.clone());
    }
    assert_eq!(b.chunk_rows(SOURCE_S).len(), rows.len(), "B holds every peer chunk of S");

    b.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("B expunges S");
    let e = b.erasure_stamp(SOURCE_S).expect("B's erasure");
    for row in &rows {
        assert!(row_stamp(row) < e, "G14: B's erasure {e:?} does not dominate held chunk {:?}", row_stamp(row));
    }
    assert_scrubbed(&b.chunk_rows(SOURCE_S), "G14 B after its own expunge");
    assert_root_null(&b, SOURCE_S, "G14 B after its own expunge");

    a.deliver_upsert("corpus_erasures", b.erasure_row(SOURCE_S));
    assert_scrubbed(&a.chunk_rows(SOURCE_S), "G14 A after B's erasure arrives");
    assert_root_null(&a, SOURCE_S, "G14 A after B's erasure arrives");
}

/// § 10 R2: a held chunk whose `logical_count` is 2147483648 (outside i32) is covered by an
/// erasure at the same physical time, both when the erasure arrives through the seam and when
/// the device expunges locally (the bounded scrub).
#[test]
fn r2_unreadable_held_chunk_stamp_is_covered() {
    let _guard = shared_lock();
    let physical = T_EXPUNGE;

    let b = Device::open("r2-seam");
    let row = unreadable_stamp_chunk(SOURCE_S, "held with a wide logical count", physical);
    let id = row_id(&row);
    b.storage.row_store().insert("chunks", row.clone()).expect("local chunk write");
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(physical, 0, 1)));
    let stored = b.chunk_row(id).expect("chunk held");
    assert_eq!(row_text(&stored), "", "R2 seam: an unreadable held stamp is covered");
    assert!(is_null(stored.get("content_hash")), "R2 seam: content_hash cleared");

    let a = Device::open("r2-local");
    a.storage.row_store().insert("chunks", row).expect("local chunk write");
    a.corpus.expunge(SOURCE_S, physical).expect("A expunges S");
    let stored = a.chunk_row(id).expect("chunk held");
    assert_eq!(row_text(&stored), "", "R2 local: an unreadable held stamp is covered");
    assert!(is_null(stored.get("content_hash")), "R2 local: content_hash cleared");
}

/// § 10 R3: the expunge writes the erasure row, the scrub and the root in one transaction. A
/// trigger refuses every `chunks` update, so the scrub fails inside the expunge: nothing the
/// expunge wrote survives (no erasure row, the text and root kept), and the source is not
/// taken out of recall (the removal runs after the transaction).
#[test]
fn k2_expunge_is_one_transaction_with_the_scrub() {
    let _guard = shared_lock();
    let a = Device::open("r3");
    a.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("A ingests S");
    let before = a.chunk_rows(SOURCE_S);
    let root_before = a.merkle_root(SOURCE_S);
    assert!(!is_null(root_before.as_ref()), "S has a root before the expunge");

    let raw = persistence_kit::sqlite_open_v2(&a.sqlite_scratch().database(), rusqlite::OpenFlags::default())
        .expect("raw SQLite connection")
        .expect("open raw connection");
    raw.execute_batch("CREATE TRIGGER r3_refuse_scrub BEFORE UPDATE ON chunks BEGIN SELECT RAISE(ABORT, 'r3: scrub refused'); END;")
        .expect("install the refusing trigger");

    let result = a.corpus.expunge(SOURCE_S, T_EXPUNGE);
    raw.execute_batch("DROP TRIGGER r3_refuse_scrub;").expect("drop the trigger");
    assert!(result.is_err(), "the refused scrub fails the expunge");
    assert!(a.erasure_rows().is_empty(), "R3: the erasure row rolled back with the refused scrub");
    assert_eq!(a.chunk_rows(SOURCE_S), before, "R3: no chunk changed");
    assert_eq!(a.merkle_root(SOURCE_S), root_before, "R3: the root is unchanged");
    assert_eq!(a.removed_at(SOURCE_S), None, "R3: the source stays in recall");
}
