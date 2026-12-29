// codechi:test rit
// Past 150 lines: the G5-G7b and G11-G13 cases of what an erasure leaves for later writes: re-ingest, pass-through and write-once, the chunk clock kept above it, and malformed erasures refused.
use super::*;

/// G5: after an erasure, A re-ingests S with different text; the new chunks hold text and
/// are recalled, and the erasure row stays. B, holding the erasure, receives the new chunks
/// with their text.
#[test]
fn g5_reingest_after_erasure_carries_new_content() {
    let _guard = shared_lock();
    let (a, shipped) = a_ingests_and_expunges("g5-a");
    let b = Device::open("g5-b");
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    let erased_stamp = a.erasure_stamp(SOURCE_S).expect("A's erasure");

    a.corpus.ingest(&multi_chunk_text("z"), SOURCE_S, T_REINGEST).expect("A re-ingests S");
    let old_ids: BTreeSet<Uuid> = shipped.iter().map(row_id).collect();
    let new_rows: Vec<_> = a.chunk_rows(SOURCE_S).into_iter().filter(|r| !old_ids.contains(&row_id(r))).collect();
    assert!(!new_rows.is_empty(), "re-ingest writes new chunks");
    for row in &new_rows {
        assert!(!row_text(row).is_empty(), "A's new chunk {} holds text", row_id(row));
        assert!(!is_null(row.get("content_hash")), "A's new chunk {} holds a content_hash", row_id(row));
        assert!(row_stamp(row) > erased_stamp, "A's new chunk is stamped after the erasure");
    }
    assert_eq!(a.erasure_stamp(SOURCE_S), Some(erased_stamp), "the erasure row survives re-ingest");

    let hits = a.corpus.recall("zalpha3 zbravo3 zcharlie3", 5, T_REINGEST).expect("recall");
    assert!(
        hits.iter().any(|h| h.chunk.source_id == SOURCE_S && !h.chunk.text.is_empty()),
        "the re-ingested S is recalled with its text"
    );

    for row in &new_rows {
        b.deliver_upsert("chunks", row.clone());
    }
    for row in &new_rows {
        let stored = b.chunk_row(row_id(row)).expect("B stores the new chunk");
        assert_eq!(row_text(&stored), row_text(row), "B keeps the new chunk's text");
        assert_eq!(stored.get("content_hash"), row.get("content_hash"));
    }
}

/// G6: the erasure row is never retracted: it survives re-ingest, `destroy_recall_index`, and
/// a seam `delete_sync` on `corpus_erasures`, which deletes nothing.
#[test]
fn g6_erasure_row_is_never_retracted() {
    let _guard = shared_lock();
    let (a, _) = a_ingests_and_expunges("g6-a");
    let stamp = a.erasure_stamp(SOURCE_S).expect("A's erasure");

    a.corpus.ingest(&multi_chunk_text("z"), SOURCE_S, T_REINGEST).expect("A re-ingests S");
    assert_eq!(a.erasure_stamp(SOURCE_S), Some(stamp), "survives re-ingest");

    a.corpus.destroy_recall_index().expect("destroy recall index");
    assert_eq!(a.erasure_stamp(SOURCE_S), Some(stamp), "survives destroy_recall_index");

    let predicate =
        StoragePredicate::Eq(Column::new("corpus_erasures", "id"), TypedValue::Uuid(erasure_uuid(SOURCE_S, stamp)));
    let deleted = a.seam().row_store().delete_sync("corpus_erasures", &predicate).expect("delete_sync");
    assert_eq!(deleted, 0, "delete_sync on corpus_erasures deletes nothing");
    assert_eq!(a.erasure_stamp(SOURCE_S), Some(stamp), "survives a seam delete_sync");
    assert_eq!(a.erasure_rows().len(), 1);
}

/// G7: with an erasure for S held, T's full rows pass through B's seam unchanged.
#[test]
fn g7_non_erased_source_passes_through_unchanged() {
    let _guard = shared_lock();
    let (a, _) = a_ingests_and_expunges("g7-a");
    a.corpus.ingest(&multi_chunk_text("t"), SOURCE_T, T_REINGEST).expect("A ingests T");
    let shipped_t = a.chunk_rows(SOURCE_T);

    let b = Device::open("g7-b");
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    for row in &shipped_t {
        b.deliver_upsert("chunks", row.clone());
    }
    for row in &shipped_t {
        let stored = b.chunk_row(row_id(row)).expect("B stores T's chunk");
        assert_eq!(row_text(&stored), row_text(row));
        assert!(!is_null(stored.get("content_hash")));
        assert_eq!(stored.get("content_hash"), row.get("content_hash"));
    }
}

/// G7b: a held chunk of the never-erased T, not covered by any erasure, is redelivered with
/// different text and content hash, through `upsert_sync` and `insert_sync`, under its typed
/// id and its text id in both cases. The stored row is unchanged and no second row appears:
/// write-once alone holds it (no erasure covers T).
#[test]
fn g7b_held_uncovered_chunk_is_write_once() {
    let _guard = shared_lock();
    let a = Device::open("g7b-a");
    a.corpus.ingest(&multi_chunk_text("t"), SOURCE_T, T_INGEST).expect("A ingests T");
    let shipped_t = a.chunk_rows(SOURCE_T);
    assert!(!shipped_t.is_empty());

    let b = Device::open("g7b-b");
    for row in &shipped_t {
        b.deliver_upsert("chunks", row.clone());
    }
    let held = b.chunk_rows(SOURCE_T);
    assert_eq!(held.len(), shipped_t.len());

    // Typed id first, then the text id in upper and in lower case; each form is checked on
    // its own so a failure names the form that broke the rule.
    for (form, id_form) in [("typed id", None), ("upper-case text id", Some(true)), ("lower-case text id", Some(false))] {
        for (write, by_insert) in [("upsert_sync", false), ("insert_sync", true)] {
            for row in &shipped_t {
                let mut sent = row.clone();
                sent.insert("text".into(), TypedValue::Text("rewritten by a peer".into()));
                sent.insert("content_hash".into(), TypedValue::Blob(vec![0xEE; 32]));
                if let Some(upper) = id_form {
                    sent.insert("id".into(), id_as_text(row, upper));
                }
                // A write onto a held chunk id returns normally as a no-op. A refusal would let
                // the backend's primary key, not write-once, keep the typed-id insert out.
                let result = if by_insert {
                    b.seam().row_store().insert_sync("chunks", sent)
                } else {
                    b.seam().row_store().upsert_sync("chunks", sent, &["id".to_string()])
                };
                result.unwrap_or_else(|e| {
                    panic!("G7b {form} by {write}: a write onto held chunk {} must return normally: {e}", row_id(row))
                });
            }
            let after = b.chunk_rows(SOURCE_T);
            for (before, now) in held.iter().zip(&after) {
                assert_eq!(row_id(now), row_id(before), "G7b {form} by {write}: rows reordered or replaced");
                assert_eq!(row_text(now), row_text(before), "G7b {form} by {write}: chunk {} text changed", row_id(before));
                assert_eq!(
                    now.get("content_hash"),
                    before.get("content_hash"),
                    "G7b {form} by {write}: chunk {} hash changed",
                    row_id(before)
                );
            }
            assert_eq!(after.len(), held.len(), "G7b {form} by {write}: a redelivered held chunk adds no row");
        }
    }
}

/// G11: A expunges S at E, reopens (a fresh chunk clock seeded from storage), and ingests S
/// again at an instant before E's physical time. Every new chunk is stamped after E, and a
/// peer that holds E stores them with their text.
#[test]
fn g11_reopen_seeds_chunk_clock_above_erasure() {
    let _guard = shared_lock();
    let (a, shipped) = a_ingests_and_expunges("g11-a");
    let e = a.erasure_stamp(SOURCE_S).expect("A's erasure");
    let a = a.reopen();

    let earlier = T_INGEST + 500;
    assert!(earlier < e.physical_time);
    a.corpus.ingest(&multi_chunk_text("n"), SOURCE_S, earlier).expect("A re-ingests S");
    let old_ids: BTreeSet<Uuid> = shipped.iter().map(row_id).collect();
    let new_rows: Vec<_> = a.chunk_rows(SOURCE_S).into_iter().filter(|r| !old_ids.contains(&row_id(r))).collect();
    assert!(!new_rows.is_empty(), "re-ingest writes new chunks");
    for row in &new_rows {
        assert!(row_stamp(row) > e, "G11: new chunk stamped {:?}, not after the erasure {e:?}", row_stamp(row));
    }

    let b = Device::open("g11-b");
    b.deliver_upsert("corpus_erasures", a.erasure_row(SOURCE_S));
    for row in &new_rows {
        b.deliver_upsert("chunks", row.clone());
    }
    for row in &new_rows {
        let stored = b.chunk_row(row_id(row)).expect("B stores the new chunk");
        assert_eq!(row_text(&stored), row_text(row), "G11: B keeps the new chunk's text");
        assert_eq!(stored.get("content_hash"), row.get("content_hash"));
    }
}

/// G12: B receives an erasure E whose physical time is ahead of B's chunk clock, then ingests
/// S at an earlier instant. Every new chunk is stamped after E. Both clock states: pending
/// (B opened, nothing stamped yet) and ready (B stamped T before E arrived).
#[test]
fn g12_received_erasure_raises_chunk_clock() {
    let _guard = shared_lock();
    let e = hlc(T_REINGEST * 4, 3, 2);
    for ready in [false, true] {
        let b = Device::open(if ready { "g12-ready" } else { "g12-pending" });
        if ready {
            b.corpus.ingest(&multi_chunk_text("t"), SOURCE_T, T_INGEST).expect("B ingests T");
        }
        b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, e));
        b.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST + 1).expect("B ingests S");
        let rows = b.chunk_rows(SOURCE_S);
        assert!(!rows.is_empty());
        for row in &rows {
            assert!(row_stamp(row) > e, "G12 (ready {ready}): chunk stamped {:?}, not after {e:?}", row_stamp(row));
            assert!(!row_text(row).is_empty(), "G12 (ready {ready}): B's own chunk keeps its text");
        }
    }
}

/// C3 refusals: an inbound `corpus_erasures` row whose `id` is not its source's erasure key,
/// whose `source_id` is not text, or whose stamp columns are not integers or out of the i32
/// range is refused with `ConstraintViolation`, and nothing is written or scrubbed.
#[test]
fn g13_malformed_or_miskeyed_erasure_is_refused() {
    let _guard = shared_lock();
    let b = Device::open("c3-refuse");
    b.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("B ingests S");
    let before = b.chunk_rows(SOURCE_S);

    let good = c_origin_erasure(SOURCE_S, hlc(T_REINGEST, 0, 2));
    let mut cases: Vec<(&str, BTreeMap<String, TypedValue>)> = Vec::new();
    let mut wrong_id = good.clone();
    wrong_id.insert("id".into(), TypedValue::Uuid(erasure_uuid(SOURCE_T, hlc(T_REINGEST, 0, 2))));
    cases.push(("mismatched id", wrong_id));
    let mut missing_id = good.clone();
    missing_id.remove("id");
    cases.push(("missing id", missing_id));
    let mut bad_source = good.clone();
    bad_source.insert("source_id".into(), TypedValue::Int(7));
    cases.push(("non-text source_id", bad_source));
    let mut bad_physical = good.clone();
    bad_physical.insert("physical_time".into(), TypedValue::Text("soon".into()));
    cases.push(("non-integer physical_time", bad_physical));
    let mut wide_logical = good.clone();
    wide_logical.insert("logical_count".into(), TypedValue::Int(i64::from(i32::MAX) + 1));
    cases.push(("logical_count outside i32", wide_logical));
    let mut wide_node = good.clone();
    wide_node.insert("node_id".into(), TypedValue::Int(i64::from(i32::MIN) - 1));
    cases.push(("node_id outside i32", wide_node));

    for (name, values) in cases {
        let upsert = b.seam().row_store().upsert_sync("corpus_erasures", values.clone(), &["id".to_string()]);
        assert!(
            matches!(upsert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "{name}: upsert_sync must be refused with ConstraintViolation, got {upsert:?}"
        );
        let insert = b.seam().row_store().insert_sync("corpus_erasures", values);
        assert!(
            matches!(insert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "{name}: insert_sync must be refused with ConstraintViolation, got {insert:?}"
        );
    }
    assert!(b.erasure_rows().is_empty(), "a refused erasure writes no row");
    assert_eq!(b.chunk_rows(SOURCE_S), before, "a refused erasure scrubs nothing");
}
