// codechi:test rit
// Past 150 lines: one case, § 13 T1, that walks every table-name spelling through each seam guard and collects every failure, so one run names every bypass.
use super::*;

/// § 13 T1: SQLite resolves table names whatever their ASCII case, so the seam guards a sync
/// write into any spelling of `chunks` or `corpus_erasures` (`T1_CHUNKS`, `T1_ERASURES`) as it
/// guards the lower-case name. On SQLite estates, by `upsert_sync` and `insert_sync`:
/// - a held scrubbed chunk sent again with replacement text stays scrubbed (write-once);
/// - a new chunk the held erasure covers is stored scrubbed; a lower-case text key is stored as
///   the typed UUID; with conflict columns `["source_id"]` a new chunk is stored, not refused;
/// - a braced key and a non-text `source_id` are refused with `ConstraintViolation`, no row added;
/// - an erasure at a lower stamp leaves the held one, a higher one is stored and scrubs the chunk
///   it covers, and an erasure under another source's key is refused;
/// - `delete_sync` deletes nothing and the erasure row remains.
///
/// The backend receives the lower-case name: a stored chunk or erasure returns a handle on
/// `chunks` or `corpus_erasures`, and on an InMemory estate (tables keyed by exact name) a
/// `chunks` `delete_sync` under each spelling deletes the chunk.
///
/// Matched exactly, each spelling would reach the SQLite backend as a plain write. Each failed check
/// is collected and the test fails once at the end, so one run names every spelling and rule
/// that bypassed a guard.
#[test]
fn t1_table_name_spelling_cannot_bypass_the_guards() {
    let _guard = shared_lock();
    let mut failures: Vec<String> = Vec::new();
    // Record a failed check and carry on.
    macro_rules! check {
        ($ok:expr, $($what:tt)+) => {
            if !$ok {
                failures.push(format!($($what)+));
            }
        };
    }
    let is_refusal = |result: &persistence_kit::StorageResult<persistence_kit::RowHandle>| {
        matches!(result, Err(persistence_kit::StorageError::ConstraintViolation { .. }))
    };
    let erased = hlc(T_EXPUNGE, 5, 2);
    // A distinct logical count (and key offset) for every chunk the gate sends.
    let mut serial: i32 = 0;

    // Chunks: write-once, coverage, key normalisation and the conflict target.
    let b = Device::open("t1-chunks");
    b.deliver_upsert("corpus_erasures", c_origin_erasure(SOURCE_S, erased));
    for table in T1_CHUNKS {
        for write in ["insert", "upsert"] {
            let case = format!("T1 {write}_sync into {table:?}");

            serial += 1;
            let held = c_origin_chunk(SOURCE_S, "pre-erasure text", hlc(T_INGEST, serial, 7));
            let id = row_id(&held);
            b.deliver_upsert("chunks", held.clone());
            let before = b.chunk_row(id).expect("the held chunk is stored");
            assert_scrubbed(std::slice::from_ref(&before), "T1 held chunk, delivered under \"chunks\"");
            let mut again = held;
            again.insert("text".into(), TypedValue::Text(format!("replacement via {table}")));
            again.insert("content_hash".into(), TypedValue::Blob(vec![0xEE; 32]));
            let result = t1_write(&b, table, again, write);
            check!(result.is_ok(), "{case}: a held chunk sent again must return normally, got {result:?}");
            let after = b.chunk_row(id);
            check!(
                after.as_ref() == Some(&before),
                "{case}: the held scrubbed chunk changed, text now {:?}",
                after.as_ref().map(row_text)
            );

            serial += 1;
            let covered = c_origin_chunk(SOURCE_S, "covered text", hlc(T_INGEST, serial, 7));
            let id = row_id(&covered);
            let result = t1_write(&b, table, covered, write);
            check!(
                matches!(&result, Ok(handle) if handle.table == "chunks"),
                "{case}: a new covered chunk must be stored under \"chunks\", got {result:?}"
            );
            match b.chunk_row(id) {
                Some(row) => check!(
                    row_text(&row).is_empty() && is_null(row.get("content_hash")),
                    "{case}: a new chunk the erasure covers is stored with text {:?}",
                    row_text(&row)
                ),
                None => failures.push(format!("{case}: the new covered chunk is not stored")),
            }

            serial += 1;
            let key = Uuid::from_u128(K1_BASE + 0x200 + serial as u128);
            let mut lower = c_origin_chunk(SOURCE_T, "lower-case key", hlc(T_INGEST, serial, 7));
            lower.insert("id".into(), spelled(key, "lower"));
            let result = t1_write(&b, table, lower, write);
            check!(result.is_ok(), "{case}: a lower-case canonical key must be accepted, got {result:?}");
            check!(b.chunk_row(key).is_some(), "{case}: a lower-case key is not stored as the typed UUID");

            if write == "upsert" {
                serial += 1;
                let fresh = c_origin_chunk(SOURCE_T, "conflict on source_id", hlc(T_INGEST, serial, 7));
                let id = row_id(&fresh);
                let result = b.seam().row_store().upsert_sync(table, fresh, &["source_id".to_string()]);
                check!(result.is_ok(), "{case}: a new chunk with conflict columns [\"source_id\"] must be stored, got {result:?}");
                check!(b.chunk_row(id).is_some(), "{case}: the new chunk with conflict columns [\"source_id\"] is not stored");
            }
        }
    }

    // Erasures: the merge to the maximum, the scrub a stored stamp runs, and the key check.
    let b = Device::open("t1-erasures");
    for (n, table) in T1_ERASURES.into_iter().enumerate() {
        let source = format!("source-T1-{n}");
        let held_rows = || {
            let predicate =
                StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(source.clone()));
            b.storage.row_store().count("corpus_erasures", Some(&predicate)).expect("count erasure rows")
        };
        b.deliver_upsert("corpus_erasures", c_origin_erasure(&source, erased));

        // Insert first: a forwarded insert onto the held key fails and writes nothing, so the
        // upsert's check is not decided by the insert.
        for write in ["insert", "upsert"] {
            let case = format!("T1 {write}_sync into {table:?}");
            let result = t1_write(&b, table, c_origin_erasure(&source, hlc(T_EXPUNGE, 3, 2)), write);
            check!(result.is_ok(), "{case}: a lower erasure must return normally, got {result:?}");
            let stored = b.erasure_stamp(&source);
            check!(stored == Some(erased), "{case}: a lower stamp replaced the held one, now {stored:?}");
        }

        for (write, chunk_logical, erasure_logical) in [("insert", 7, 9), ("upsert", 10, 11)] {
            let case = format!("T1 {write}_sync into {table:?}");
            // Stamped after every erasure stamp held so far, so it is stored with its text.
            let chunk = c_origin_chunk(&source, "after the held erasure", hlc(T_EXPUNGE, chunk_logical, 2));
            let id = row_id(&chunk);
            b.deliver_upsert("chunks", chunk);
            let arrived = b.chunk_row(id).expect("the chunk is stored");
            assert!(!row_text(&arrived).is_empty(), "T1 {table:?}: the chunk after the held erasure keeps its text");

            let higher = hlc(T_EXPUNGE, erasure_logical, 2);
            let result = t1_write(&b, table, c_origin_erasure(&source, higher), write);
            check!(
                matches!(&result, Ok(handle) if handle.table == "corpus_erasures"),
                "{case}: a higher erasure must be stored under \"corpus_erasures\", got {result:?}"
            );
            let stored = b.erasure_stamp(&source);
            check!(stored == Some(higher), "{case}: a higher stamp is not stored, held {stored:?}");
            let row = b.chunk_row(id).expect("the chunk is held");
            check!(
                row_text(&row).is_empty() && is_null(row.get("content_hash")),
                "{case}: a higher erasure leaves the chunk it covers with text {:?}",
                row_text(&row)
            );
        }

        let mut stranger = c_origin_erasure(&source, hlc(T_EXPUNGE, 20, 2));
        stranger.insert("id".into(), TypedValue::Uuid(erasure_uuid(&format!("{source}-other"), hlc(T_EXPUNGE, 20, 2))));
        for write in ["insert", "upsert"] {
            let case = format!("T1 {write}_sync into {table:?}");
            let result = t1_write(&b, table, stranger.clone(), write);
            check!(is_refusal(&result), "{case}: an erasure under another source's key must be refused, got {result:?}");
        }
        let rows = held_rows();
        check!(rows == 4, "T1 {table:?}: {source} holds {rows} immutable facts, expected 4");
    }

    // The erasure delete.
    let b = Device::open("t1-delete");
    for (n, table) in T1_ERASURES.into_iter().enumerate() {
        let source = format!("source-T1-delete-{n}");
        b.deliver_upsert("corpus_erasures", c_origin_erasure(&source, erased));
        let predicate =
            StoragePredicate::Eq(Column::new("corpus_erasures", "id"), TypedValue::Uuid(erasure_uuid(&source, erased)));
        let deleted = b.seam().row_store().delete_sync(table, &predicate);
        check!(matches!(deleted, Ok(0)), "T1 delete_sync on {table:?} must delete nothing, got {deleted:?}");
        let stored = b.erasure_stamp(&source);
        check!(stored == Some(erased), "T1 delete_sync on {table:?}: the erasure row is gone, held {stored:?}");
    }

    // A `chunks` delete is forwarded under the lower-case name. Only the InMemory backend shows
    // the name it receives: its tables are keyed by exact name and an unknown one is refused
    // with `InvalidQuery`, where SQLite resolves every spelling to `chunks`.
    let b = Device::open_on("t1-chunk-delete", Backend::InMemory);
    for table in T1_CHUNKS {
        serial += 1;
        let row = c_origin_chunk(SOURCE_T, "deleted by a peer", hlc(T_INGEST, serial, 7));
        let id = row_id(&row);
        b.deliver_upsert("chunks", row);
        let predicate = StoragePredicate::Eq(Column::new("chunks", "id"), TypedValue::Uuid(id));
        let deleted = b.seam().row_store().delete_sync(table, &predicate);
        check!(matches!(deleted, Ok(1)), "T1 delete_sync on {table:?} (InMemory) must delete the chunk, got {deleted:?}");
        check!(b.chunk_row(id).is_none(), "T1 delete_sync on {table:?} (InMemory): the chunk is still held");
    }

    // Chunk refusals. Rows are counted with `count`, which decodes no id: a forwarded braced key
    // would sit in the UUID column and fail a full row read.
    let b = Device::open("t1-refusals");
    let chunk_count = || b.storage.row_store().count("chunks", None).expect("count chunk rows");
    for table in T1_CHUNKS {
        for write in ["insert", "upsert"] {
            let case = format!("T1 {write}_sync into {table:?}");

            serial += 1;
            let mut braced = c_origin_chunk(SOURCE_T, "braced key", hlc(T_INGEST, serial, 7));
            let id = row_id(&braced);
            braced.insert("id".into(), TypedValue::Text(format!("{{{}}}", id.hyphenated())));
            let before = chunk_count();
            let result = t1_write(&b, table, braced, write);
            check!(is_refusal(&result), "{case}: a chunk under a braced key must be refused, got {result:?}");
            check!(chunk_count() == before, "{case}: a chunk under a braced key adds a row");

            serial += 1;
            let mut integer = c_origin_chunk(SOURCE_T, "integer source_id", hlc(T_INGEST, serial, 7));
            integer.insert("source_id".into(), TypedValue::Int(7));
            let before = chunk_count();
            let result = t1_write(&b, table, integer, write);
            check!(is_refusal(&result), "{case}: a chunk with an integer source_id must be refused, got {result:?}");
            check!(chunk_count() == before, "{case}: a chunk with an integer source_id adds a row");
        }
    }

    assert!(
        failures.is_empty(),
        "T1: {} check(s) failed, a table-name spelling bypassed a guard:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
