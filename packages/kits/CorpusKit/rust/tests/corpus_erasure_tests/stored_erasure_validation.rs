// codechi:test rit
// Past 150 lines: the two stored-erasure validation cases; the first walks every corrupt key and stamp spelling through each public read and seam write.
use super::*;

/// A stored `corpus_erasures` row is accepted by fact reads only when its `id` is the UUIDv5 key
/// of its own `source_id` and full-width stamp, as a typed UUID or canonical hyphenated text in
/// any letter case. InMemory retains the text as received. A key of another source or stamp,
/// a simple, braced or urn spelling, a non-UUID key, or an unreadable stamp makes public reads
/// that reach the row fail with `DecodingFailure`. Direct `insert_sync` and `upsert_sync` calls
/// through the inbound seam refuse a chunk of that source with `BackendError` and write no row;
/// these calls do not exercise a sync transport. Fresh Corpus open also rejects these corrupt
/// rows, and `all_erasures` rejects a non-text source. Separate `record_erasure` cases check
/// refusal before insertion for corrupt held source facts at a new or occupied requested key.
#[test]
fn stored_erasure_fact_key_must_match_own_source_and_stamp() {
    let _guard = shared_lock();
    let stamp = hlc(T_EXPUNGE, 0, 2);
    let later = hlc(T_EXPUNGE, 1, 2);
    let key = erasure_uuid(SOURCE_S, stamp);
    let text = key.hyphenated().to_string();
    let mut failures: Vec<String> = Vec::new();
    // Record a failed check and carry on, so one run names every case that breaks the rule.
    macro_rules! check {
        ($ok:expr, $($what:tt)+) => {
            if !$ok {
                failures.push(format!($($what)+));
            }
        };
    }

    // A stored fact for S at `stamp` under the given `id`.
    let row_with = |id: TypedValue| {
        let mut row = c_origin_erasure(SOURCE_S, stamp);
        row.insert("id".into(), id);
        row
    };
    let mut torn_stamp = row_with(TypedValue::Uuid(key));
    torn_stamp.insert("physical_time".into(), TypedValue::Text("soon".into()));
    let cases = [
        ("typed key", true, row_with(TypedValue::Uuid(key))),
        ("upper-case text key", true, row_with(TypedValue::Text(text.to_uppercase()))),
        ("lower-case text key", true, row_with(TypedValue::Text(text.to_lowercase()))),
        ("mixed-case text key", true, row_with(spelled(key, "mixed"))),
        ("typed key of another source", false, row_with(TypedValue::Uuid(erasure_uuid(SOURCE_T, stamp)))),
        ("typed key of another stamp", false, row_with(TypedValue::Uuid(erasure_uuid(SOURCE_S, later)))),
        ("simple text key", false, row_with(TypedValue::Text(key.simple().to_string()))),
        ("braced text key", false, row_with(TypedValue::Text(format!("{{{text}}}")))),
        ("urn text key", false, row_with(TypedValue::Text(key.urn().to_string()))),
        ("integer key", false, row_with(TypedValue::Int(1))),
        ("unreadable physical_time", false, torn_stamp),
    ];

    // Each stored row, planted on an open InMemory estate so the raw row shows the id as stored.
    for (name, accept, row) in &cases {
        let b = Device::open_on("stored-key", Backend::InMemory);
        let planted = row.get("id").cloned();
        b.storage.row_store().insert("corpus_erasures", row.clone()).expect("plant the stored erasure row");
        let raw_id = b.erasure_rows().first().and_then(|r| r.get("id").cloned());
        check!(raw_id == planted, "{name}: the stored id is {raw_id:?}, not the planted value {planted:?}");

        let store = CorpusErasureStore::new(Arc::clone(&b.storage));
        let read = store.erasure_stamp(SOURCE_S);
        let all = store.all_erasures();
        if *accept {
            check!(matches!(&read, Ok(Some(held)) if *held == stamp), "{name}: erasure_stamp is {read:?}, expected {stamp:?}");
            check!(
                matches!(&all, Ok(facts) if *facts == vec![(SOURCE_S.to_string(), stamp)]),
                "{name}: all_erasures is {all:?}, expected the one fact of S"
            );
            continue;
        }
        check!(
            matches!(&read, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
            "{name}: erasure_stamp must fail with DecodingFailure, got {read:?}"
        );
        check!(
            matches!(&all, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
            "{name}: all_erasures must fail with DecodingFailure, got {all:?}"
        );
        for write in ["insert", "upsert"] {
            let chunk = c_origin_chunk(SOURCE_S, "written past a corrupt key", hlc(T_INGEST, 0, 7));
            let id = row_id(&chunk);
            let result = t1_write(&b, "chunks", chunk, write);
            check!(
                matches!(&result, Err(persistence_kit::StorageError::BackendError { .. })),
                "{name}: an inbound {write}_sync of S's chunk must fail with BackendError, got {result:?}"
            );
            check!(b.chunk_row(id).is_none(), "{name}: an inbound {write}_sync of S's chunk wrote a row");
        }
    }

    // A stored fact whose source_id is not text cannot be folded into any source's read.
    let b = Device::open_on("stored-source", Backend::InMemory);
    let mut integer_source = row_with(TypedValue::Uuid(key));
    integer_source.insert("source_id".into(), TypedValue::Int(7));
    b.storage.row_store().insert("corpus_erasures", integer_source).expect("plant the malformed source row");
    let all = CorpusErasureStore::new(Arc::clone(&b.storage)).all_erasures();
    check!(
        matches!(&all, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
        "a stored fact whose source_id is not text must fail all_erasures with DecodingFailure, got {all:?}"
    );

    // The global fold at Corpus open. Each estate is fresh and the corrupt row is planted before
    // its first open, so the chunk clock seeds from it: estate_clock/chunk_seeding.rs seeds once per storage.
    for (name, accept, row) in &cases {
        let storage: Arc<dyn Storage> =
            Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
        storage.migrate(&CorpusErasureStore::schema_declaration()).expect("declare the erasure table");
        storage.row_store().insert("corpus_erasures", row.clone()).expect("plant before the first open");
        let opened = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic);
        if *accept {
            check!(opened.is_ok(), "{name}: a valid stored key must open, got {:?}", opened.as_ref().err());
        } else {
            check!(
                matches!(&opened, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
                "{name}: Corpus open must fail with DecodingFailure over the corrupt fact, got {:?}",
                opened.as_ref().err()
            );
        }
    }

    // A corrupt held source fact refuses record_erasure before insertion, both for a new key
    // and for an occupied requested key. Both cases can fail at the held-source scan.
    let fresh = hlc(T_EXPUNGE, 9, 2);
    let b = Device::open_on("record-held", Backend::InMemory);
    let mut held_corrupt = c_origin_erasure(SOURCE_S, stamp);
    held_corrupt.insert("id".into(), TypedValue::Uuid(erasure_uuid(SOURCE_S, later)));
    b.storage.row_store().insert("corpus_erasures", held_corrupt).expect("plant the held corrupt fact");
    let before = b.erasure_rows();
    let recorded = CorpusErasureStore::new(Arc::clone(&b.storage)).record_erasure(SOURCE_S, fresh);
    check!(
        matches!(&recorded, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
        "record_erasure over a corrupt held fact must fail with DecodingFailure, got {recorded:?}"
    );
    check!(b.erasure_rows() == before, "record_erasure over a corrupt held fact inserted a fact");

    let b = Device::open_on("record-occupied", Backend::InMemory);
    let mut occupied = c_origin_erasure(SOURCE_S, stamp);
    occupied.insert("id".into(), TypedValue::Uuid(erasure_uuid(SOURCE_S, later)));
    b.storage.row_store().insert("corpus_erasures", occupied).expect("plant the occupying fact");
    let before = b.erasure_rows();
    let recorded = CorpusErasureStore::new(Arc::clone(&b.storage)).record_erasure(SOURCE_S, later);
    check!(
        matches!(&recorded, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
        "record_erasure at a requested key held by a corrupt row must fail with DecodingFailure, got {recorded:?}"
    );
    check!(b.erasure_rows() == before, "record_erasure at a requested key held by a corrupt row inserted a fact");

    // Valid facts: duplicates fold to the held maximum and rewrite nothing, in either order.
    let b = Device::open_on("record-valid", Backend::InMemory);
    let store = CorpusErasureStore::new(Arc::clone(&b.storage));
    check!(matches!(store.record_erasure(SOURCE_S, stamp), Ok(held) if held == stamp), "the first delivery must fold to its own stamp");
    let snapshot = b.erasure_rows();
    check!(matches!(store.record_erasure(SOURCE_S, stamp), Ok(held) if held == stamp), "a duplicate delivery must fold to the held stamp");
    check!(b.erasure_rows() == snapshot, "a duplicate delivery rewrote a fact");
    check!(matches!(store.record_erasure(SOURCE_S, later), Ok(held) if held == later), "a higher stamp must fold to the maximum");
    check!(matches!(store.record_erasure(SOURCE_S, stamp), Ok(held) if held == later), "a lower delivery after a higher must fold to the maximum");
    check!(matches!(store.record_erasure(SOURCE_T, stamp), Ok(held) if held == stamp), "T's first fact must fold to its own stamp");
    let facts = store.all_erasures();
    check!(
        matches!(&facts, Ok(all) if *all == vec![(SOURCE_S.to_string(), stamp), (SOURCE_S.to_string(), later), (SOURCE_T.to_string(), stamp)]),
        "all_erasures must rank every fact by source and then stamp, got {facts:?}"
    );

    assert!(failures.is_empty(), "{} check(s) failed:\n{}", failures.len(), failures.join("\n"));
}

/// `record_erasure` at a requested key that a corrupt row already occupies. A valid older fact of S
/// keeps the S scan answering, so the refusal can only come from validating the occupying row: its
/// `source_id` is not text, so the S scan never sees it.
#[test]
fn stored_erasure_requested_key_must_validate_occupied_row() {
    let _guard = shared_lock();
    let older = hlc(T_EXPUNGE, 0, 2);
    let requested = hlc(T_EXPUNGE, 1, 2);
    let b = Device::open_on("occupied-key", Backend::InMemory);
    b.storage.row_store().insert("corpus_erasures", c_origin_erasure(SOURCE_S, older)).expect("plant the valid older fact");
    let mut torn = c_origin_erasure(SOURCE_S, requested);
    torn.insert("source_id".into(), TypedValue::Int(7));
    b.storage.row_store().insert("corpus_erasures", torn).expect("plant the torn row at the requested key");

    let store = CorpusErasureStore::new(Arc::clone(&b.storage));
    assert_eq!(
        store.erasure_stamp(SOURCE_S).expect("the older fact is readable before the write"),
        Some(older),
        "the older fact answers the S scan before record_erasure"
    );
    let before = b.erasure_rows();
    let recorded = store.record_erasure(SOURCE_S, requested);
    assert!(
        matches!(&recorded, Err(corpus_kit::CorpusKitError::DecodingFailure(_))),
        "record_erasure at a requested key held by a torn row must fail with DecodingFailure, got {recorded:?}"
    );
    assert_eq!(b.erasure_rows(), before, "the refused write left every row unchanged");
}
