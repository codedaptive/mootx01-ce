// codechi:test zit
use queuekit::{FilesystemBackend, QueueBackend, StreamId, MAX_CLAIM_IDENTIFIER_UTF8_BYTES};

#[path = "../identifier_length_support.rs"]
mod support;
use support::{
    assert_invalid, centroid_ids, fresh_id, over_limit_job_id, over_limit_stream, CENTROID_STREAM,
    CLOCK_HLC, WIDEST_HLC,
};

use crate::filesystem_support::{stamped_job, TempDir};

#[test]
fn filesystem_accepts_centroid_checkpoint_job_id() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    let (first, second) = centroid_ids();
    assert_eq!(first.len(), 69);
    fs.write(&stamped_job(CENTROID_STREAM, &first, WIDEST_HLC)).unwrap();
    assert_eq!(fs.write_batch(&[stamped_job(CENTROID_STREAM, &second, WIDEST_HLC)]).unwrap(), 1);
    let mut drained: Vec<String> = fs
        .drain_available_for_stream(&StreamId(CENTROID_STREAM.into()), 10)
        .unwrap()
        .into_iter()
        .map(|(j, _)| j.id.0)
        .collect();
    drained.sort();
    assert_eq!(drained, vec![first, second]);
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_write_refuses_stream_over_limit() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    assert_invalid(fs.write(&stamped_job(&over_limit_stream(), &fresh_id(), CLOCK_HLC)), "write");
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_write_counts_utf8_bytes() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    let wide = "\u{00E9}".repeat(88);
    assert_invalid(fs.write(&stamped_job(&wide, "jj", CLOCK_HLC)), "write");
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_write_refuses_job_id_over_limit() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    assert_invalid(fs.write(&stamped_job("encode", &over_limit_job_id(), CLOCK_HLC)), "write");
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_write_batch_refuses_before_any_file() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    let batch = [stamped_job("encode", &fresh_id(), CLOCK_HLC), stamped_job(&over_limit_stream(), &fresh_id(), CLOCK_HLC)];
    assert_invalid(fs.write_batch(&batch), "write_batch");
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_refuses_one_byte_over_the_bound() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    let over = stamped_job(&"s".repeat(89), &"a".repeat(89), WIDEST_HLC);
    assert_invalid(fs.write(&over), "write");
    assert_invalid(fs.write_batch(std::slice::from_ref(&over)), "write_batch");
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[test]
fn filesystem_at_the_bound_writes_and_drains() {
    let dir = TempDir::new();
    let fs = FilesystemBackend::new(&dir.path, 1).unwrap();
    let stream = "s".repeat(89);
    let first = stamped_job(&stream, &"a".repeat(88), WIDEST_HLC);
    let second = stamped_job(&stream, &"b".repeat(88), WIDEST_HLC);
    assert_eq!(stream.len() + first.id.0.len(), MAX_CLAIM_IDENTIFIER_UTF8_BYTES);
    fs.write(&first).unwrap();
    assert_eq!(fs.write_batch(std::slice::from_ref(&second)).unwrap(), 1);
    let all = fs.drain_available(1).unwrap();
    assert_eq!(all.iter().map(|(j, _)| j.id.clone()).collect::<Vec<_>>(), vec![first.id.clone()]);
    let scoped = fs.drain_available_for_stream(&StreamId(stream.clone()), 10).unwrap();
    assert_eq!(scoped.iter().map(|(j, _)| j.id.clone()).collect::<Vec<_>>(), vec![second.id.clone()]);
    assert_eq!(fs.pending_count().unwrap(), 0);
}

#[cfg(feature = "persistencekit")]
mod persistencekit {
    use super::*;
    use crate::kit_job_support::make_backend;
    use persistence_kit::{BackendConfiguration, EstateConfiguration};
    use queuekit::{PersistenceKitBackend, QueueCheckpointStore, QueueKit, MAX_STREAM_ID_UTF8_BYTES};
    use std::sync::Arc;

    #[test]
    fn persistencekit_refuses_every_invalid_identifier_class() {
        let pk = make_backend();
        for bad in ["", ".", "..", "a/b", "a\\b", "a\u{0}b", "a\u{1F}b", "a\u{7F}b"] {
            for candidate in [stamped_job(bad, &fresh_id(), CLOCK_HLC), stamped_job("encode", bad, CLOCK_HLC)] {
                assert_invalid(pk.write(&candidate), &format!("write {candidate:?}"));
                let batch = [stamped_job("encode", &fresh_id(), CLOCK_HLC), candidate.clone()];
                assert_invalid(pk.write_batch(&batch), &format!("write_batch {candidate:?}"));
            }
        }
        assert_eq!(pk.pending_count().unwrap(), 0);
    }

    #[test]
    fn persistencekit_accepts_centroid_checkpoint_job_id() {
        let pk = make_backend();
        let (first, second) = centroid_ids();
        pk.write(&stamped_job(CENTROID_STREAM, &first, CLOCK_HLC)).unwrap();
        assert_eq!(pk.write_batch(&[stamped_job(CENTROID_STREAM, &second, CLOCK_HLC)]).unwrap(), 1);
        let mut drained: Vec<String> = pk
            .drain_available_for_stream(&StreamId(CENTROID_STREAM.into()), 10)
            .unwrap()
            .into_iter()
            .map(|(j, _)| j.id.0)
            .collect();
        drained.sort();
        assert_eq!(drained, vec![first, second]);
    }

    #[test]
    fn persistencekit_refuses_over_limit_stream_and_job_id() {
        let pk = make_backend();
        for candidate in [
            stamped_job(&over_limit_stream(), &fresh_id(), CLOCK_HLC),
            stamped_job("encode", &over_limit_job_id(), CLOCK_HLC),
            stamped_job(&"s".repeat(89), &"a".repeat(89), CLOCK_HLC),
        ] {
            assert_invalid(pk.write(&candidate), "write");
            let batch = [stamped_job("encode", &fresh_id(), CLOCK_HLC), candidate.clone()];
            assert_invalid(pk.write_batch(&batch), "write_batch");
        }
        assert_eq!(pk.pending_count().unwrap(), 0);
    }

    #[test]
    fn persistencekit_at_the_bound_writes_and_drains() {
        let pk = make_backend();
        let stream = "s".repeat(89);
        let at_limit = stamped_job(&stream, &"a".repeat(88), CLOCK_HLC);
        pk.write(&at_limit).unwrap();
        let drained = pk.drain_available_for_stream(&StreamId(stream), 10).unwrap();
        assert_eq!(drained.iter().map(|(j, _)| j.id.clone()).collect::<Vec<_>>(), vec![at_limit.id]);
    }

    /// A SQLite estate's checkpoint store; its lease file lives beside the
    /// database in `dir`.
    fn sqlite_checkpoints(dir: &TempDir) -> QueueCheckpointStore {
        let storage = Arc::new(
            persistence_kit::SqliteStorage::new(EstateConfiguration::new(
                uuid::Uuid::new_v4(),
                BackendConfiguration::Sqlite {
                    path: dir.path.join("queue.sqlite").to_string_lossy().into_owned(),
                    busy_timeout_secs: 5.0,
                },
            ))
            .unwrap(),
        );
        PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
        QueueCheckpointStore::new(&QueueKit::new(PersistenceKitBackend::new(storage))).unwrap()
    }

    /// Over `MAX_STREAM_ID_UTF8_BYTES` (a 177-byte stream),
    /// `acquire_drain_lease` returns `InvalidIdentifier`; it does not return
    /// `Ok(None)`, which callers read as "another drainer holds it".
    #[test]
    fn drain_lease_refuses_over_limit_stream_with_an_error() {
        let dir = TempDir::new();
        let store = sqlite_checkpoints(&dir);
        assert_invalid(store.acquire_drain_lease(&StreamId(over_limit_stream())).map(|l| l.is_some()), "over limit");
        assert_invalid(store.acquire_drain_lease(&StreamId("a/b".into())).map(|l| l.is_some()), "path separator");
    }

    #[test]
    fn drain_lease_acquires_a_stream_at_the_limit() {
        let rows = [
            ("ascii", "s".repeat(MAX_STREAM_ID_UTF8_BYTES), format!("{}.drain.lease", "s".repeat(176))),
            ("utf8", "\u{00e9}".repeat(88), format!("{}.drain.lease", "_".repeat(88))),
        ];
        for (label, stream, expected) in rows {
            let dir = TempDir::new();
            let store = sqlite_checkpoints(&dir);
            let lease = store.acquire_drain_lease(&StreamId(stream)).unwrap();
            assert!(lease.is_some(), "{label}: lease not acquired");
            let mut leases: Vec<String> = std::fs::read_dir(&dir.path)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|name| name.ends_with(".drain.lease"))
                .collect();
            leases.sort();
            assert_eq!(leases, vec![expected], "{label}");
            drop(lease);
        }
    }
}
