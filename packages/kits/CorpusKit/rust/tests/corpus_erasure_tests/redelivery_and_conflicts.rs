// codechi:test rit
use super::*;

/// § 11 K1 (b): a chunk of the never-erased T held under one spelling of its key (typed, or
/// canonical text in upper, lower or mixed case) is redelivered under every other spelling with
/// changed text and content hash, by `upsert_sync` and by `insert_sync`. Exactly one row holds
/// the key afterwards, with its first text and hash. Stored as the received text, a mixed-case
/// held id escaped the held-key lookup and the redelivery added a second row. The erasure half:
/// an erasure sent under each spelling of its key, at rising stamps, stays one typed row.
#[test]
fn k1_redelivery_under_another_spelling_is_write_once() {
    let _guard = shared_lock();
    let b = Device::open("k1b");
    for (n, first) in SPELLINGS.into_iter().enumerate() {
        let id = Uuid::from_u128(K1_BASE + 0x100 + n as u128);
        let logical = i32::try_from(n).expect("small offset");
        let mut row = c_origin_chunk(SOURCE_T, &format!("first under {first}"), hlc(T_INGEST, logical, 7));
        row.insert("id".into(), spelled(id, first));
        let first_hash = row.get("content_hash").cloned();
        b.deliver_upsert("chunks", row.clone());
        for again in SPELLINGS.into_iter().filter(|again| *again != first) {
            for write in ["upsert", "insert"] {
                let mut sent = row.clone();
                sent.insert("id".into(), spelled(id, again));
                sent.insert("text".into(), TypedValue::Text(format!("rewritten under {again}")));
                sent.insert("content_hash".into(), TypedValue::Blob(vec![0xEE; 32]));
                let seam = b.seam();
                let written = if write == "upsert" {
                    seam.row_store().upsert_sync("chunks", sent, &["id".to_string()])
                } else {
                    seam.row_store().insert_sync("chunks", sent)
                };
                let case = format!("K1 (b) held under {first}, sent under {again} by {write}_sync");
                written.unwrap_or_else(|e| panic!("{case}: a write onto a held key must return normally: {e}"));
                let copies: Vec<_> = b.chunk_rows(SOURCE_T).into_iter().filter(|r| row_id(r) == id).collect();
                assert_eq!(copies.len(), 1, "{case}: exactly one row holds the key");
                assert_eq!(row_text(&copies[0]), format!("first under {first}"), "{case}: text unchanged");
                assert_eq!(copies[0].get("content_hash"), first_hash.as_ref(), "{case}: content_hash unchanged");
            }
        }
    }
    assert_eq!(b.chunk_rows(SOURCE_T).len(), SPELLINGS.len(), "K1 (b): one row per key");
    assert_eq!(ids_not_typed(&b, "chunks"), 0, "K1 (b): every chunk key is stored as the typed UUID");

    for n in 0..SPELLINGS.len() {
        let logical = i32::try_from(n).expect("small offset");
        let stamp = hlc(T_EXPUNGE, logical, 2);
        let key = erasure_uuid(SOURCE_S, stamp);
        for spelling in SPELLINGS {
            let mut values = c_origin_erasure(SOURCE_S, stamp);
            values.insert("id".into(), spelled(key, spelling));
            b.deliver_upsert("corpus_erasures", values);
        }
        assert_eq!(b.erasure_rows().len(), n + 1, "K1 (b): one row per fact whatever the spelling");
    }
    assert_eq!(b.erasure_rows().len(), 4, "K1 (b): four immutable facts, no spelling duplicates");
    assert_eq!(b.erasure_stamp(SOURCE_S), Some(hlc(T_EXPUNGE, 3, 2)), "K1 (b): the erasure keeps the maximum stamp");
    assert_eq!(ids_not_typed(&b, "corpus_erasures"), 0, "K1 (b): the erasure key is stored as the typed UUID");
}

/// § 12 M2, chunks: with a chunk of S and a chunk of T held, a new-id chunk of S arrives by
/// `upsert_sync` with conflict columns `["source_id"]` and with `[]`, on the InMemory and the
/// SQLite backend. The new chunk is stored with its text, and both held chunks are unchanged in
/// every column. The seam conflicts on `id` whatever the caller names. Forwarded, the InMemory
/// backend selects the held row whose `source_id` matches (or, with no columns, any held row)
/// and overwrites it, `id` included, and SQLite refuses the `["source_id"]` write with
/// `DuplicateKey`.
#[test]
fn m2_upsert_conflicts_on_id_whatever_the_caller_names_for_chunks() {
    let _guard = shared_lock();
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for conflict in m2_conflict_columns() {
            let case = format!("M2 chunks, {backend:?}, conflict columns {conflict:?}");
            let b = Device::open_on("m2-chunks", backend);
            let held_s = c_origin_chunk(SOURCE_S, "held chunk of S", hlc(T_INGEST, 0, 7));
            let held_t = c_origin_chunk(SOURCE_T, "held chunk of T", hlc(T_INGEST, 1, 7));
            b.deliver_upsert("chunks", held_s.clone());
            b.deliver_upsert("chunks", held_t.clone());
            let before: Vec<_> = [&held_s, &held_t]
                .into_iter()
                .map(|row| b.chunk_row(row_id(row)).unwrap_or_else(|| panic!("{case}: chunk {} is held", row_id(row))))
                .collect();

            let mut new_s = c_origin_chunk(SOURCE_S, "new chunk of S", hlc(T_INGEST, 2, 7));
            new_s.insert("content_hash".into(), TypedValue::Blob(vec![0x6B; 32]));
            b.seam()
                .row_store()
                .upsert_sync("chunks", new_s.clone(), &conflict)
                .unwrap_or_else(|e| panic!("{case}: a new-id chunk must be stored, not refused: {e}"));

            for held in &before {
                let now = b.chunk_row(row_id(held)).unwrap_or_else(|| panic!("{case}: held chunk {} is gone", row_id(held)));
                assert_eq!(&now, held, "{case}: held chunk {} changed", row_id(held));
            }
            let stored = b.chunk_row(row_id(&new_s)).unwrap_or_else(|| panic!("{case}: the new chunk is not stored"));
            assert_eq!(row_text(&stored), "new chunk of S", "{case}: the new chunk keeps its text");
            assert_eq!(stored.get("content_hash"), new_s.get("content_hash"), "{case}: the new chunk keeps its hash");
            assert_eq!(b.chunk_rows(SOURCE_S).len(), 2, "{case}: S holds its held chunk and the new one");
            assert_eq!(b.chunk_rows(SOURCE_T).len(), 1, "{case}: T holds its one chunk");
        }
    }
}

/// § 12 M2, erasures: with S's erasure held, on the InMemory and the SQLite backend, rows
/// arrive by `upsert_sync` with conflict columns `["source_id"]` and with `[]`: T's erasure (a
/// new key) is stored beside S's, which is unchanged; S's erasure at a lower stamp leaves S's row
/// unchanged; at a higher stamp S's row takes it (the max-merge rule, V3) and T's is unchanged.
/// One row per source throughout.
#[test]
fn m2_upsert_conflicts_on_id_whatever_the_caller_names_for_erasures() {
    let _guard = shared_lock();
    let held = hlc(T_EXPUNGE, 5, 2);
    let t_stamp = hlc(T_EXPUNGE, 1, 3);
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for conflict in m2_conflict_columns() {
            let case = format!("M2 corpus_erasures, {backend:?}, conflict columns {conflict:?}");
            let b = Device::open_on("m2-erasures", backend);
            b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, held));
            let held_s = b.erasure_row(SOURCE_S);
            let deliver = |values: BTreeMap<String, TypedValue>, what: &str| {
                b.seam()
                    .row_store()
                    .upsert_sync("corpus_erasures", values, &conflict)
                    .unwrap_or_else(|e| panic!("{case}: {what} must return normally: {e}"));
            };

            deliver(c_origin_erasure(SOURCE_T, t_stamp), "T's new erasure");
            assert_eq!(b.erasure_row(SOURCE_S), held_s, "{case}: S's erasure changed by T's");
            assert_eq!(b.erasure_stamp(SOURCE_T), Some(t_stamp), "{case}: T's erasure is stored");
            assert_eq!(b.erasure_rows().len(), 2, "{case}: one erasure row per source");
            let held_t = b.erasure_row(SOURCE_T);

            deliver(c_origin_erasure(SOURCE_S, hlc(T_EXPUNGE, 4, 2)), "S's erasure at a lower stamp");
            assert_eq!(b.erasure_row(SOURCE_S), held_s, "{case}: a lower fact leaves the maximum fact unchanged");
            assert_eq!(b.erasure_rows().len(), 3, "{case}: the lower stamp is a separate immutable fact");

            let higher = hlc(T_EXPUNGE, 6, 2);
            deliver(c_origin_erasure(SOURCE_S, higher), "S's erasure at a higher stamp");
            assert_eq!(b.erasure_stamp(SOURCE_S), Some(higher), "{case}: S's erasure keeps the maximum stamp");
            assert_eq!(row_id(&b.erasure_row(SOURCE_S)), erasure_uuid(SOURCE_S, higher), "{case}: the higher fact has its own key");
            assert!(b.erasure_rows().contains(&held_s), "{case}: S's held fact remains unchanged");
            assert_eq!(b.erasure_row(SOURCE_T), held_t, "{case}: T's erasure changed by S's");
            assert_eq!(b.erasure_rows().len(), 4, "{case}: every distinct source/stamp pair is retained");
        }
    }
}
