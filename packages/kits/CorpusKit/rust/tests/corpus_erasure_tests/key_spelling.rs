// codechi:test rit
// Past 150 lines: the § 10 R4-R6 and § 11 K1 cases, how the seam reads key and source spellings; R4 alone covers every UUID spelling on both tables.
use super::*;

/// § 10 R4: an inbound erasure whose `id` is text in a braced, simple (no hyphens) or urn
/// spelling of the source's erasure key is not a key to the seam: it is refused with
/// `ConstraintViolation` and nothing is written. A chunk whose `id` is text in such a spelling
/// is refused the same way, by `upsert_sync` and by `insert_sync`, before write-once is read,
/// whether or not a chunk with that UUID is held, and adds no row (forwarded, it would store
/// a non-UUID in `chunks.id`). The canonical 36-character hyphenated text, upper or lower
/// case, is accepted for both tables.
#[test]
fn r4_non_canonical_uuid_text_is_not_a_key() {
    let _guard = shared_lock();
    let b = Device::open("r4");
    let stamp = hlc(T_EXPUNGE, 0, 2);
    let key = erasure_uuid(SOURCE_S, stamp);
    let spellings = [
        ("braced", format!("{{{}}}", key.hyphenated())),
        ("simple", key.simple().to_string()),
        ("urn", key.urn().to_string()),
        ("braced upper", format!("{{{}}}", key.hyphenated()).to_uppercase()),
    ];
    for (name, text) in spellings {
        let mut values = c_origin_erasure(SOURCE_S, stamp);
        values.insert("id".into(), TypedValue::Text(text.clone()));
        let upsert = b.seam().row_store().upsert_sync("corpus_erasures", values.clone(), &["id".to_string()]);
        assert!(
            matches!(upsert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "R4 {name} id {text}: upsert_sync must be refused with ConstraintViolation, got {upsert:?}"
        );
        let insert = b.seam().row_store().insert_sync("corpus_erasures", values);
        assert!(
            matches!(insert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "R4 {name} id {text}: insert_sync must be refused with ConstraintViolation, got {insert:?}"
        );
    }
    assert!(b.erasure_rows().is_empty(), "R4: a refused erasure writes no row");

    for (name, text) in [("upper", key.hyphenated().to_string().to_uppercase()), ("lower", key.hyphenated().to_string())] {
        let mut values = c_origin_erasure(SOURCE_S, stamp);
        values.insert("id".into(), TypedValue::Text(text));
        b.seam()
            .row_store()
            .upsert_sync("corpus_erasures", values, &["id".to_string()])
            .unwrap_or_else(|e| panic!("R4 canonical {name}-case id must be accepted: {e}"));
    }
    assert_eq!(b.erasure_stamp(SOURCE_S), Some(stamp), "R4: the canonical spellings store the erasure");
    assert_eq!(b.erasure_rows().len(), 1);

    // The chunk row count is read with `count`, which decodes no id: a forwarded
    // non-canonical id would sit in the UUID column and fail a full row read.
    let chunk_count = || b.storage.row_store().count("chunks", None).expect("count chunk rows");
    let chunk_stamp = hlc(T_INGEST, 0, 7);
    let held_row = c_origin_chunk(SOURCE_T, "held under the canonical key", chunk_stamp);
    let held_id = row_id(&held_row);
    b.deliver_upsert("chunks", held_row);
    let not_held_id = Uuid::new_v4();
    for (held, id) in [("held", held_id), ("not held", not_held_id)] {
        let spellings = [
            ("braced", format!("{{{}}}", id.hyphenated())),
            ("simple", id.simple().to_string()),
            ("urn", id.urn().to_string()),
            ("braced upper", format!("{{{}}}", id.hyphenated()).to_uppercase()),
        ];
        for (name, text) in spellings {
            let mut values = c_origin_chunk(SOURCE_T, &format!("chunk keyed {name}"), chunk_stamp);
            values.insert("id".into(), TypedValue::Text(text.clone()));
            let before = chunk_count();
            let upsert = b.seam().row_store().upsert_sync("chunks", values.clone(), &["id".to_string()]);
            assert!(
                matches!(upsert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
                "R4 {held} chunk {name} id {text}: upsert_sync must be refused with ConstraintViolation, got {upsert:?}"
            );
            let insert = b.seam().row_store().insert_sync("chunks", values);
            assert!(
                matches!(insert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
                "R4 {held} chunk {name} id {text}: insert_sync must be refused with ConstraintViolation, got {insert:?}"
            );
            assert_eq!(chunk_count(), before, "R4 {held} chunk {name} id {text}: a refused chunk adds no row");
        }
    }
    let stored = |id: Uuid| {
        b.chunk_rows(SOURCE_T).into_iter().find(|row| row_id(row) == id).map(|row| row_text(&row))
    };
    assert_eq!(stored(held_id).as_deref(), Some("held under the canonical key"), "R4: the held chunk is unchanged");
    assert_eq!(stored(not_held_id), None, "R4: no chunk is written under a refused id");

    for (name, write) in [("upper", "upsert"), ("lower", "upsert"), ("upper", "insert"), ("lower", "insert")] {
        let id = Uuid::new_v4();
        let text = if name == "upper" { id.hyphenated().to_string().to_uppercase() } else { id.hyphenated().to_string() };
        let mut values = c_origin_chunk(SOURCE_T, &format!("canonical {name}"), chunk_stamp);
        values.insert("id".into(), TypedValue::Text(text));
        let before = chunk_count();
        let seam = b.seam();
        let written = if write == "upsert" {
            seam.row_store().upsert_sync("chunks", values, &["id".to_string()])
        } else {
            seam.row_store().insert_sync("chunks", values)
        };
        written.unwrap_or_else(|e| panic!("R4 canonical {name}-case chunk id must be accepted by {write}_sync: {e}"));
        assert_eq!(chunk_count(), before + 1, "R4 canonical {name}-case chunk id adds its row");
        assert_eq!(stored(id).as_deref(), Some(format!("canonical {name}").as_str()), "R4 canonical {name}: reads back");
    }
}

/// § 10 R5: a held erasure row whose stamp cannot be read (`logical_count` or `node_id`
/// outside i32) is an error, not "no erasure": the public read fails with `DecodingFailure`,
/// and a chunk of the source arriving through the seam is refused, not written as received.
#[test]
fn r5_unreadable_held_erasure_stamp_is_an_error() {
    let _guard = shared_lock();
    for (name, column, value) in [
        ("logical_count", "logical_count", i64::from(i32::MAX) + 1),
        ("node_id", "node_id", i64::from(i32::MIN) - 1),
    ] {
        let b = Device::open("r5");
        let mut planted = c_origin_erasure(SOURCE_S, hlc(T_EXPUNGE, 0, 2));
        planted.insert(column.into(), TypedValue::Int(value));
        b.storage.row_store().insert("corpus_erasures", planted).expect("plant the unreadable erasure row");

        let read = CorpusErasureStore::new(Arc::clone(&b.storage)).erasure_stamp(SOURCE_S);
        assert!(
            matches!(read, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
            "R5 {name}: erasure_stamp must fail with DecodingFailure, got {read:?}"
        );
        let all = CorpusErasureStore::new(Arc::clone(&b.storage)).all_erasures();
        assert!(
            matches!(all, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
            "R5 {name}: all_erasures must fail with DecodingFailure, got {all:?}"
        );

        let row = c_origin_chunk(SOURCE_S, "arrives over an unreadable erasure", hlc(T_INGEST, 0, 7));
        let id = row_id(&row);
        let delivered = b.seam().row_store().upsert_sync("chunks", row, &["id".to_string()]);
        assert!(delivered.is_err(), "R5 {name}: the chunk write must fail, got {delivered:?}");
        assert!(b.chunk_row(id).is_none(), "R5 {name}: the chunk is not written as received");
    }
}

/// § 10 R6: a chunk write through the seam whose `source_id` is missing or not text is refused
/// with `ConstraintViolation` and nothing is written, by `upsert_sync` and by `insert_sync`.
/// A non-text `source_id` would otherwise pass the erasure check and land as text through the
/// column's TEXT affinity.
#[test]
fn r6_chunk_without_text_source_is_refused() {
    let _guard = shared_lock();
    let b = Device::open("r6");
    // An erasure is held for the source the integer would be read as, so a bypass would land
    // text the erasure covers.
    b.deliver_upsert("corpus_erasures", c_origin_erasure("7", hlc(T_REINGEST, 0, 2)));
    let mut integer = c_origin_chunk(SOURCE_S, "integer source id", hlc(T_INGEST, 0, 7));
    integer.insert("source_id".into(), TypedValue::Int(7));
    let mut missing = c_origin_chunk(SOURCE_S, "missing source id", hlc(T_INGEST, 1, 7));
    missing.remove("source_id");
    for (name, values) in [("integer source_id", integer), ("missing source_id", missing)] {
        let id = row_id(&values);
        let upsert = b.seam().row_store().upsert_sync("chunks", values.clone(), &["id".to_string()]);
        assert!(
            matches!(upsert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "R6 {name}: upsert_sync must be refused with ConstraintViolation, got {upsert:?}"
        );
        let insert = b.seam().row_store().insert_sync("chunks", values);
        assert!(
            matches!(insert, Err(persistence_kit::StorageError::ConstraintViolation { .. })),
            "R6 {name}: insert_sync must be refused with ConstraintViolation, got {insert:?}"
        );
        assert!(b.chunk_row(id).is_none(), "R6 {name}: nothing is written");
    }
}

/// § 11 K1 (a): chunks of S arrive under a lower-case and a mixed-case canonical text id, by
/// `upsert_sync` and by `insert_sync`, before any erasure is held, so each is stored with its
/// text. A covering erasure that arrives later, and separately a local expunge, then scrubs
/// every one of them: no row of S keeps text or content_hash, the root is NULL, and every id is
/// stored as the typed UUID. Stored as the received text, the lower- and mixed-case ids
/// escaped the bounded scrub, which matches rows by the typed key (upper-case text on SQLite).
#[test]
fn k1_text_spelled_chunk_keys_are_stored_typed_and_scrubbed() {
    let _guard = shared_lock();
    for (case, local) in [("K1 (a) covering erasure", false), ("K1 (a) local expunge", true)] {
        let b = Device::open(if local { "k1a-local" } else { "k1a-seam" });
        let sent = [("lower", "upsert"), ("mixed", "upsert"), ("lower", "insert"), ("mixed", "insert")];
        for (n, (spelling, write)) in sent.into_iter().enumerate() {
            let id = Uuid::from_u128(K1_BASE + n as u128);
            let logical = i32::try_from(n).expect("small offset");
            let mut row = c_origin_chunk(SOURCE_S, &format!("{spelling} id by {write}"), hlc(T_INGEST, logical, 7));
            row.insert("id".into(), spelled(id, spelling));
            let seam = b.seam();
            let written = if write == "upsert" {
                seam.row_store().upsert_sync("chunks", row, &["id".to_string()])
            } else {
                seam.row_store().insert_sync("chunks", row)
            };
            written.unwrap_or_else(|e| panic!("{case}: {spelling}-case id by {write}_sync must be accepted: {e}"));
        }
        let held = b.chunk_rows(SOURCE_S);
        assert_eq!(held.len(), sent.len(), "{case}: every chunk is stored once");
        assert!(held.iter().all(|row| !row_text(row).is_empty()), "{case}: uncovered on arrival, stored with text");

        if local {
            b.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("B expunges S");
        } else {
            b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, hlc(T_EXPUNGE, 0, 2)));
        }
        let after = b.chunk_rows(SOURCE_S);
        assert_eq!(after.len(), sent.len(), "{case}: the scrub adds and drops no row");
        assert_scrubbed(&after, case);
        assert_root_null(&b, SOURCE_S, case);
        assert_eq!(ids_not_typed(&b, "chunks"), 0, "{case}: every received spelling is stored as the typed UUID");
    }
}
