// codechi:test rit
use super::*;

/// Gate G2: chunks stamped either side of 2^40 ms (2004-11-03) and of 2^41 ms (2039-09-07) page in
/// time order. Each stamp is `physical_time` with logical count 0. Packed 40-bit order would put
/// each post-boundary chunk ahead of the pre-boundary chunks before it, so this fails on the packed
/// sort. Written out of order through BundleStore on SQLite and on InMemory.
#[test]
fn chunks_either_side_of_2039_page_in_time_order() {
    let _guard = shared_lock();
    // Fixture guard: the first three stamps straddle 2^40 ms and the last two straddle 2^41 ms.
    assert!(EARLY_MILLIS < PACKED_FIELD_LIMIT_MILLIS && PACKED_FIELD_LIMIT_MILLIS < MIDDLE_MILLIS);
    assert!(
        LATE_MILLIS < BEFORE_2039_MILLIS
            && BEFORE_2039_MILLIS < PACKED_FIELD_NEXT_LIMIT_MILLIS
            && PACKED_FIELD_NEXT_LIMIT_MILLIS < AFTER_2039_MILLIS
    );
    let filed = [
        sample_chunk("src-after-2039", 0, "filed first, stamped after 2^41", AFTER_2039_MILLIS),
        sample_chunk("src-late", 0, "filed second, stamped latest of the 2^40 pair", LATE_MILLIS),
        sample_chunk("src-early", 0, "filed third, stamped earliest", EARLY_MILLIS),
        sample_chunk("src-before-2039", 0, "filed fourth, stamped before 2^41", BEFORE_2039_MILLIS),
        sample_chunk("src-middle", 0, "filed last, stamped between the 2^40 pair", MIDDLE_MILLIS),
    ];

    let in_memory: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let in_memory_store = BundleStore::open(in_memory).expect("open bundle store in memory");
    in_memory_store.insert(&filed, FILED_MILLIS).expect("file out of order in memory");
    assert_physical_order_across_the_boundary(&in_memory_store, "InMemory");

    let scratch = ScratchDir::new("boundary-order");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.0.join("estate.sqlite3").to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let sqlite: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite estate"));
    let sqlite_store = BundleStore::open(sqlite).expect("open bundle store on sqlite");
    sqlite_store.insert(&filed, FILED_MILLIS).expect("file out of order on sqlite");
    assert_physical_order_across_the_boundary(&sqlite_store, "SQLite");
}

/// Gate G8: `insert` stamps `created_at` with the instant the caller gives. The value is read back
/// from the stored row, not from the chunk, and it is the given instant rather than the wall clock.
#[test]
fn insert_stamps_created_at_with_the_given_instant() {
    let _guard = shared_lock();
    const GIVEN_MILLIS: i64 = 1_750_000_000_123;
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = BundleStore::open(Arc::clone(&storage)).expect("open bundle store");
    let chunk = sample_chunk("src-created", 0, "stamped at the given instant", 100);
    store.insert(std::slice::from_ref(&chunk), GIVEN_MILLIS).expect("insert");

    let rows = storage
        .row_store()
        .query("chunks", None, &[], None, None)
        .expect("read the chunk rows");
    assert_eq!(rows.len(), 1, "one chunk row is stored");
    assert!(
        matches!(rows[0].get("created_at"), Some(TypedValue::Timestamp(ms)) if *ms == GIVEN_MILLIS),
        "created_at must hold the instant given to insert, got {:?}",
        rows[0].get("created_at")
    );
}
