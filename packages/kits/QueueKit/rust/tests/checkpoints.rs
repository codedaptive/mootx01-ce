#![cfg(feature = "persistencekit")]
// codechi:test rit
use crate::kit_job_support::make_kit;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration};
use queuekit::{
    JobId, PersistenceKitBackend, QueueBackend, QueueCheckpointStore, QueueKit, StreamId, HLC,
};
use std::sync::Arc;

#[test]
fn checkpoint_cas_is_retained_and_not_runnable() {
    let queue = make_kit();
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let id = JobId("checkpoint".into());
    let stream = StreamId("checkpoints".into());
    let stamp = HLC {
        physical_time: 1,
        logical_count: 0,
        node_id: 1,
    };
    assert!(store
        .compare_and_swap(&id, &stream, None, b"first", stamp)
        .unwrap());
    assert!(!store
        .compare_and_swap(&id, &stream, None, b"second", stamp)
        .unwrap());
    assert!(store
        .compare_and_swap(&id, &stream, Some(b"first"), b"second", stamp)
        .unwrap());
    assert!(!store
        .compare_and_swap(&id, &stream, Some(b"first"), b"first", stamp)
        .unwrap());
    assert!(queue.backend().drain_available(100_000).unwrap().is_empty());
    assert!(queue.backend().completed(None).unwrap().is_empty());
    let reopened = QueueCheckpointStore::new(&queue).unwrap();
    assert_eq!(
        reopened.read(&id, &stream).unwrap(),
        Some(b"second".to_vec())
    );
}

#[test]
fn delete_removes_retained_checkpoint() {
    let queue = make_kit();
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let id = JobId("checkpoint".into());
    let stream = StreamId("checkpoints".into());
    let stamp = HLC {
        physical_time: 1,
        logical_count: 0,
        node_id: 1,
    };
    assert!(store
        .compare_and_swap(&id, &stream, None, b"evidence", stamp)
        .unwrap());
    assert_eq!(store.read(&id, &stream).unwrap(), Some(b"evidence".to_vec()));

    assert!(
        store.delete(&id, &stream).unwrap(),
        "the row was present, so delete must report true"
    );
    assert_eq!(
        store.read(&id, &stream).unwrap(),
        None,
        "the checkpoint must be gone, not merely marked done"
    );

    // Idempotent: deleting an already-absent checkpoint is not an error.
    assert!(
        !store.delete(&id, &stream).unwrap(),
        "deleting an absent checkpoint must report false, not error"
    );
}

#[test]
fn delete_is_scoped_to_exact_id() {
    let queue = make_kit();
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let stream = StreamId("checkpoints".into());
    let target_id = JobId("target".into());
    let other_id = JobId("other".into());
    let stamp = HLC {
        physical_time: 1,
        logical_count: 0,
        node_id: 1,
    };
    assert!(store
        .compare_and_swap(&target_id, &stream, None, b"evidence", stamp)
        .unwrap());
    assert!(store
        .compare_and_swap(&other_id, &stream, None, b"evidence", stamp)
        .unwrap());

    let _ = store.delete(&target_id, &stream).unwrap();

    assert_eq!(store.read(&target_id, &stream).unwrap(), None);
    assert_eq!(
        store.read(&other_id, &stream).unwrap(),
        Some(b"evidence".to_vec()),
        "a different job on the same stream must survive"
    );
}


/// Derived lanes may checkpoint the same wing/room UUID. The queue table's
/// globally unique envelope key must not collapse their stream identities.
#[test]
fn same_subject_in_distinct_streams_and_legacy_rows_remains_independent() {
    use persistence_kit::{Column, StoragePredicate as P, TypedValue as V};
    use std::collections::BTreeMap;
    use persistence_kit::Storage;

    let directory = std::env::temp_dir().join(format!("queue-checkpoint-streams-{}", uuid::Uuid::new_v4()));
    let storage = Arc::new(persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: directory.join("queue.sqlite").to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )).unwrap());
    PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(storage.clone()));
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let id = JobId("shared-wing-uuid".into());
    let lsa = StreamId("lsa".into());
    let centroid = StreamId("centroid".into());
    let stamp = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    assert!(store.compare_and_swap(&id, &lsa, None, b"lsa-v1", stamp).unwrap());

    // Simulate a legacy row: its id is the raw subject UUID.
    let table = "queuekit_jobs";
    storage.row_store().update(table,
        BTreeMap::from([("id".into(), V::Text(id.0.clone()))]),
        &P::Eq(Column::new(table, "stream_id"), V::Text(lsa.0.clone())),
    ).unwrap();
    assert_eq!(store.read(&id, &lsa).unwrap(), Some(b"lsa-v1".to_vec()));
    assert!(store.compare_and_swap(&id, &centroid, None, b"centroid-v1", stamp).unwrap());
    assert!(store.compare_and_swap(&id, &lsa, Some(b"lsa-v1"), b"lsa-v2", stamp).unwrap());
    assert!(!store.compare_and_swap(&id, &centroid, Some(b"lsa-v2"), b"bad", stamp).unwrap());
    assert_eq!(store.payloads(&centroid).unwrap(), vec![b"centroid-v1".to_vec()]);
    assert!(store.delete(&id, &lsa).unwrap());
    assert_eq!(store.read(&id, &centroid).unwrap(), Some(b"centroid-v1".to_vec()));
    assert!(store.compare_and_swap(&id, &lsa, None, b"lsa-v3", stamp).unwrap());
    let reopened = QueueCheckpointStore::new(&queue).unwrap();
    assert_eq!(reopened.read(&id, &lsa).unwrap(), Some(b"lsa-v3".to_vec()));
    assert_eq!(reopened.read(&id, &centroid).unwrap(), Some(b"centroid-v1".to_vec()));
    assert!(queue.backend().drain_available(100_000).unwrap().is_empty());
    drop(reopened); drop(store); drop(queue); drop(storage);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn same_checkpoint_id_on_two_streams_does_not_collide() {
    let queue = make_kit();
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let id = JobId("state".into());
    let refresh = StreamId("p05-container-refresh".into());
    let sweep = StreamId("anomaly-sweep-checkpoints".into());
    let stamp = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    assert!(store.compare_and_swap(&id, &refresh, None, b"dirty", stamp).unwrap());
    assert!(store.compare_and_swap(&id, &sweep, None, b"cursor", stamp).unwrap());
    assert_eq!(store.read(&id, &refresh).unwrap().as_deref(), Some(&b"dirty"[..]));
    assert_eq!(store.read(&id, &sweep).unwrap().as_deref(), Some(&b"cursor"[..]));
    assert!(store.delete(&id, &sweep).unwrap());
    assert_eq!(store.read(&id, &sweep).unwrap(), None);
    assert_eq!(store.read(&id, &refresh).unwrap().as_deref(), Some(&b"dirty"[..]));
}

// slow: 451 checkpoints is the floor: IDS_PER_QUERY of 450 (rust/src/checkpoint/ids_per_query.rs:6) plus one, crossing the keyed-read chunk.
// Its cost is PersistenceKit InMemory (whole-state clone per transaction, inmemory.rs:813; linear IN-list checks per candidate row, inmemory.rs:2045), reported to that lane (QueueKit NOTE #9667).
#[test]
fn keyed_payload_read_and_prefix_probe() {
    use queuekit::{CheckpointPrecondition, QueueCheckpointWrite};
    let queue = make_kit();
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let stream = StreamId("keyed".into());
    let other = StreamId("other".into());
    let stamp = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    assert!(store.commit(&(0..451).map(|i| QueueCheckpointWrite {
        id: JobId(format!("lane:{i}")),
        stream: stream.clone(),
        precondition: CheckpointPrecondition::Payload(None),
        payload: Some(format!("p{i}").into_bytes()),
    }).collect::<Vec<_>>(), stamp).unwrap());
    assert!(store.compare_and_swap(&JobId("lane:5".into()), &other, None, b"other", stamp).unwrap());
    let mut asked: Vec<JobId> = (0..451).map(|i| JobId(format!("lane:{i}"))).collect();
    asked.push(JobId("absent".into()));
    asked.push(JobId("lane:5".into()));
    let rows = store.payloads_by_id(&stream, &asked).unwrap();
    assert_eq!(rows.len(), 451);
    let map: std::collections::HashMap<String, Vec<u8>> = rows.into_iter().map(|(id, p)| (id.0, p)).collect();
    assert_eq!(map["lane:5"], b"p5".to_vec());
    assert!(store.payloads_by_id(&stream, &[]).unwrap().is_empty());
    assert!(store.has_checkpoint(&stream, "lane:").unwrap());
    assert!(!store.has_checkpoint(&stream, "nope:").unwrap());
    assert!(!store.has_checkpoint(&StreamId("empty".into()), "lane:").unwrap());
}

/// A checkpoint store over each persistent shape the kit ships: InMemory and SQLite.
fn each_store(body: impl Fn(&QueueCheckpointStore)) {
    let memory: Arc<dyn persistence_kit::Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    let path = std::env::temp_dir().join(format!("checkpoint-commit-{}.sqlite", uuid::Uuid::new_v4()));
    let sqlite: Arc<dyn persistence_kit::Storage> = Arc::new(persistence_kit::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 })).unwrap());
    for storage in [memory, sqlite] {
        PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
        let queue = QueueKit::new(PersistenceKitBackend::new(storage));
        body(&QueueCheckpointStore::new(&queue).unwrap());
    }
    for suffix in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{suffix}", path.display())); }
}

/// `commit` applies every write or none: a precondition that does not hold
/// leaves every row as it was, including the unfenced writes queued beside it;
/// a payload of `None` deletes.
#[test]
fn commit_is_all_or_nothing() {
    use queuekit::{CheckpointPrecondition as Pre, QueueCheckpointWrite as W};
    each_store(|store| {
        let (summary, details) = (StreamId("summary".into()), StreamId("details".into()));
        let stamp = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
        let w = |id: &str, stream: &StreamId, pre: Pre, payload: Option<&[u8]>| W {
            id: JobId(id.into()), stream: stream.clone(), precondition: pre, payload: payload.map(<[u8]>::to_vec) };
        assert!(store.commit(&[
            w("lane", &summary, Pre::Payload(None), Some(b"v1")),
            w("s1|lane", &details, Pre::None, Some(b"m1")),
            w("s2|lane", &details, Pre::None, Some(b"m2")),
        ], stamp).unwrap());
        // A stale fence: nothing lands, not even the unfenced rows.
        assert!(!store.commit(&[
            w("s3|lane", &details, Pre::None, Some(b"m3")),
            w("s1|lane", &details, Pre::None, None),
            w("lane", &summary, Pre::Payload(Some(b"stale".to_vec())), Some(b"v2")),
        ], stamp).unwrap());
        assert_eq!(store.read(&JobId("lane".into()), &summary).unwrap().as_deref(), Some(&b"v1"[..]));
        assert_eq!(store.read(&JobId("s1|lane".into()), &details).unwrap().as_deref(), Some(&b"m1"[..]));
        assert!(store.read(&JobId("s3|lane".into()), &details).unwrap().is_none());
        // An absent-expected row that exists is a stale fence too.
        assert!(!store.commit(&[w("lane", &summary, Pre::Payload(None), Some(b"v2"))], stamp).unwrap());
        // The current fence: replace, insert, and delete together.
        assert!(store.commit(&[
            w("lane", &summary, Pre::Payload(Some(b"v1".to_vec())), Some(b"v2")),
            w("s1|lane", &details, Pre::None, None),
            w("s2|lane", &details, Pre::None, Some(b"m2b")),
            w("s3|lane", &details, Pre::None, Some(b"m3")),
        ], stamp).unwrap());
        assert_eq!(store.read(&JobId("lane".into()), &summary).unwrap().as_deref(), Some(&b"v2"[..]));
        assert!(store.read(&JobId("s1|lane".into()), &details).unwrap().is_none());
        assert_eq!(store.read(&JobId("s2|lane".into()), &details).unwrap().as_deref(), Some(&b"m2b"[..]));
        assert!(store.commit(&[], stamp).unwrap());
    });
}

/// `payloads_with_prefix` returns exactly the rows whose id starts with the
/// prefix, with their ids, from one stream only.
#[test]
fn prefix_read_returns_only_matching_ids() {
    use queuekit::{CheckpointPrecondition as Pre, QueueCheckpointWrite as W};
    each_store(|store| {
        let (members, other) = (StreamId("members".into()), StreamId("other".into()));
        let stamp = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
        let rows = [("a|lane:1", &members), ("a|lane:2", &members), ("ab|lane:1", &members), ("b|lane:1", &members), ("a|lane:3", &other)];
        let writes: Vec<W> = rows.iter().map(|(id, stream)| W { id: JobId((*id).into()), stream: (*stream).clone(),
            precondition: Pre::None, payload: Some(id.as_bytes().to_vec()) }).collect();
        assert!(store.commit(&writes, stamp).unwrap());
        let found = store.payloads_with_prefix(&members, "a|").unwrap();
        assert_eq!(found.iter().map(|(id, _)| id.0.as_str()).collect::<Vec<_>>(), vec!["a|lane:1", "a|lane:2"]);
        assert!(found.iter().all(|(id, payload)| id.0.as_bytes() == payload.as_slice()));
        assert!(store.payloads_with_prefix(&members, "c|").unwrap().is_empty());
    });
}
