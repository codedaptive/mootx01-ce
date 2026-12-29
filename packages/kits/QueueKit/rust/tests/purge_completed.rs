// codechi:test rit
// purge_completed.rs — bounded removal of old done jobs (SPEC B-10; R-321, S-301).
//
// `purge_completed(stream, submitted_before_ms, limit)` removes up to `limit`
// done jobs of `stream` whose submit HLC physical_time is before the cutoff,
// oldest submit HLC first, and returns the count removed. `limit == 0` removes
// nothing. It never touches new or in-flight jobs, other streams, or
// checkpoint rows. On the Filesystem backend a done job is a done/ file that
// decodes as a Job and has a done/<job_id>.signal; the purge removes both, and
// leaves a done/ file with no signal and a signal whose job is still in cur/.
//
// Shared vectors (the Swift twins use the same numbers): P = 1_700_000_000_000,
// streams "s" and "t", cutoff P + 5.
//
// The SQLite case is Rust-only: the Swift test target has no SQLite storage, so
// it has no twin (an R-14 exception).

use std::path::PathBuf;

use queuekit::{
    encode_job, encode_signal, filename_for_job, Job, JobId, ObservationStatus,
    QueueBackend, QueueError, QueueKit, SignalFile, StreamId, HLC,
};
use serde_json::Map;

use crate::filesystem_support::{make_backend, TempDir};

const P: i64 = 1_700_000_000_000;
const CUTOFF: i64 = P + 5;

fn stream(name: &str) -> StreamId {
    StreamId(name.to_string())
}

/// A job submitted at physical time `P + offset` on `stream`.
fn make_job(id: &str, stream_name: &str, offset: i64) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: stream(stream_name),
        submitted_at: HLC { physical_time: P + offset, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: format!("payload-{}", id).into_bytes(),
        extensions: Map::new(),
    }
}

/// Write, drain and complete(Done) each job, leaving it done.
fn make_done(backend: &dyn QueueBackend, jobs: &[Job]) {
    for job in jobs {
        backend.write(job).unwrap();
    }
    for job in jobs {
        backend.drain_available_for_stream(&job.stream_id, 100).unwrap();
        backend.complete(&job.id, ObservationStatus::Done, Vec::new()).unwrap();
    }
}

fn completed_ids(backend: &dyn QueueBackend, stream_name: &str) -> Vec<String> {
    let s = stream(stream_name);
    backend.completed(Some(&s)).unwrap().into_iter().map(|job| job.id.0).collect()
}

/// a P+1, b P+2, c P+3, d P+5, g P+9, all done on "s".
fn five_done_jobs() -> Vec<Job> {
    vec![
        make_job("a", "s", 1),
        make_job("b", "s", 2),
        make_job("c", "s", 3),
        make_job("d", "s", 5),
        make_job("g", "s", 9),
    ]
}

/// The three jobs before the cutoff go; d (at the cutoff) and g stay.
fn assert_removes_the_oldest_before_the_cutoff(backend: &dyn QueueBackend) -> Vec<Job> {
    let jobs = five_done_jobs();
    make_done(backend, &jobs);
    assert_eq!(backend.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 3);
    assert_eq!(completed_ids(backend, "s"), vec!["d", "g"]);
    jobs
}

/// The limit bounds each call, oldest first; limit 0 removes nothing; a purge
/// with nothing left before the cutoff returns 0.
fn assert_bounded_and_idempotent(backend: &dyn QueueBackend) {
    make_done(backend, &five_done_jobs());
    let s = stream("s");
    assert_eq!(backend.purge_completed(&s, CUTOFF, 2).unwrap(), 2);
    assert_eq!(completed_ids(backend, "s"), vec!["c", "d", "g"]);
    assert_eq!(backend.purge_completed(&s, CUTOFF, 0).unwrap(), 0);
    assert_eq!(completed_ids(backend, "s"), vec!["c", "d", "g"]);
    assert_eq!(backend.purge_completed(&s, CUTOFF, 2).unwrap(), 1);
    assert_eq!(backend.purge_completed(&s, CUTOFF, 2).unwrap(), 0);
    assert_eq!(completed_ids(backend, "s"), vec!["d", "g"]);
}

/// Done a on "s" and x on "t"; f on "s" claimed; e on "s" left new. Only a goes.
fn assert_spares_new_cur_and_other_streams(backend: &dyn QueueBackend) {
    make_done(backend, &[make_job("a", "s", 1), make_job("x", "t", 1)]);
    let s = stream("s");
    backend.write(&make_job("f", "s", 0)).unwrap();
    assert_eq!(backend.drain_available_for_stream(&s, 100).unwrap().len(), 1);
    backend.write(&make_job("e", "s", 0)).unwrap();

    assert_eq!(backend.purge_completed(&s, CUTOFF, 10).unwrap(), 1);
    assert!(completed_ids(backend, "s").is_empty());
    assert_eq!(completed_ids(backend, "t"), vec!["x"]);
    assert_eq!(backend.pending_count_for_stream(&s).unwrap(), 1);
    let in_flight: Vec<String> = backend.in_flight().unwrap().into_iter().map(|j| j.id.0).collect();
    assert_eq!(in_flight, vec!["f"]);
}

/// Three done jobs tied on physical time P+1: h3 (logical 0, node 1) is the
/// oldest submit HLC, then h2 (logical 0, node 2), then h1 (logical 1, node 1).
/// One-at-a-time purges remove them in that order: ties on physical time break
/// on logical count, then node id.
fn assert_orders_tied_submit_times(backend: &dyn QueueBackend) {
    let tied = |id: &str, logical_count: i32, node_id: i32| Job {
        submitted_at: HLC { physical_time: P + 1, logical_count, node_id },
        ..make_job(id, "s", 1)
    };
    make_done(backend, &[tied("h1", 1, 1), tied("h2", 0, 2), tied("h3", 0, 1)]);
    let s = stream("s");
    assert_eq!(backend.purge_completed(&s, CUTOFF, 1).unwrap(), 1);
    assert_eq!(completed_ids(backend, "s"), vec!["h2", "h1"]);
    assert_eq!(backend.purge_completed(&s, CUTOFF, 1).unwrap(), 1);
    assert_eq!(completed_ids(backend, "s"), vec!["h1"]);
    assert_eq!(backend.purge_completed(&s, CUTOFF, 1).unwrap(), 1);
    assert!(completed_ids(backend, "s").is_empty());
    assert_eq!(backend.purge_completed(&s, CUTOFF, 1).unwrap(), 0);
}

fn signal_path(dir: &TempDir, id: &str) -> PathBuf {
    dir.done().join(format!("{}.signal", id))
}

#[test]
fn filesystem_purge_removes_the_oldest_done_jobs_before_the_cutoff() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let jobs = assert_removes_the_oldest_before_the_cutoff(&backend);
    for (job, kept) in jobs.iter().zip([false, false, false, true, true]) {
        assert_eq!(dir.done().join(filename_for_job(job)).exists(), kept, "job file of {}", job.id.0);
        assert_eq!(signal_path(&dir, &job.id.0).exists(), kept, "signal of {}", job.id.0);
    }
}

#[test]
fn filesystem_purge_is_bounded_and_idempotent() {
    let dir = TempDir::new();
    assert_bounded_and_idempotent(&make_backend(&dir));
}

#[test]
fn filesystem_purge_orders_tied_submit_times_by_logical_count_then_node() {
    let dir = TempDir::new();
    assert_orders_tied_submit_times(&make_backend(&dir));
}

#[test]
fn filesystem_purge_spares_new_cur_and_other_streams() {
    let dir = TempDir::new();
    assert_spares_new_cur_and_other_streams(&make_backend(&dir));
}

#[test]
fn filesystem_purge_spares_unsignalled_and_refused_files_and_orphan_signals() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let a = make_job("a", "s", 1);
    make_done(&backend, std::slice::from_ref(&a));

    let garbage = dir.done().join("garbage");
    std::fs::write(&garbage, b"not a job").unwrap();
    let u = make_job("u", "s", 1);
    let u_file = dir.done().join(filename_for_job(&u));
    std::fs::write(&u_file, encode_job(&u)).unwrap();
    let o = make_job("o", "s", 1);
    backend.write(&o).unwrap();
    assert_eq!(backend.drain_available_for_stream(&stream("s"), 100).unwrap().len(), 1);
    let o_signal = signal_path(&dir, "o");
    let signal = SignalFile {
        job_id: o.id.clone(),
        status: ObservationStatus::Done,
        artifacts: Vec::new(),
        completed_at: HLC { physical_time: P + 2, logical_count: 0, node_id: 1 },
    };
    std::fs::write(&o_signal, encode_signal(&signal)).unwrap();

    assert_eq!(backend.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 1);
    assert!(!dir.done().join(filename_for_job(&a)).exists());
    assert!(!signal_path(&dir, "a").exists());
    assert!(garbage.exists(), "an undecodable done/ file stays");
    assert!(u_file.exists(), "a done/ job with no signal stays");
    assert!(o_signal.exists(), "a signal whose job is in cur/ stays");
    assert!(dir.cur().join(filename_for_job(&o)).exists(), "the in-flight job stays in cur/");
}

/// Whether a 0o000 directory refuses a listing for this process. Root ignores
/// directory modes, so the listing-failure test would inject no fault and is
/// skipped. Probed with a read, as tests/watch_drain_errors.rs probes with a
/// write: `libc` is not a dependency, so there is no euid check.
#[cfg(unix)]
fn listing_is_refused_at_mode_000() -> bool {
    use std::os::unix::fs::PermissionsExt;
    let probe = TempDir::new();
    std::fs::set_permissions(&probe.path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let refused = std::fs::read_dir(&probe.path).is_err();
    std::fs::set_permissions(&probe.path, std::fs::Permissions::from_mode(0o755)).unwrap();
    refused
}

/// A done/ that cannot be listed surfaces as BackendUnavailable, never as
/// "nothing to purge" (SPEC B-10).
#[cfg(unix)]
#[test]
fn filesystem_purge_surfaces_a_done_listing_failure() {
    use std::os::unix::fs::PermissionsExt;
    if !listing_is_refused_at_mode_000() {
        return;
    }
    /// Sets done/ back to 0o755 when dropped, before the TempDir removes it.
    struct RestoreMode(PathBuf);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    make_done(&backend, &[make_job("a", "s", 1)]);
    let _restore = RestoreMode(dir.done());
    std::fs::set_permissions(dir.done(), std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = backend.purge_completed(&stream("s"), CUTOFF, 10);
    assert!(matches!(result, Err(QueueError::BackendUnavailable(_))), "{result:?}");
}

#[test]
fn filesystem_purge_of_a_missing_done_directory_removes_nothing() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    std::fs::remove_dir_all(dir.done()).unwrap();
    assert_eq!(backend.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 0);
}

#[test]
fn filesystem_purge_skips_a_job_whose_id_is_not_a_path_component() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job_file = dir.done().join("planted-s-x-y");
    std::fs::write(&job_file, encode_job(&make_job("x/y", "s", 1))).unwrap();
    std::fs::create_dir(dir.done().join("x")).unwrap();
    let signal = dir.done().join("x").join("y.signal");
    std::fs::write(&signal, b"signal").unwrap();

    assert_eq!(backend.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 0);
    assert!(job_file.exists());
    assert!(signal.exists());
}

#[test]
fn facade_purge_completed_runs_the_backend_purge() {
    let dir = TempDir::new();
    let boxed: Box<dyn QueueBackend> = Box::new(make_backend(&dir));
    let queue = QueueKit::new(boxed);
    make_done(queue.backend().as_ref(), &[make_job("a", "s", 1), make_job("b", "s", 2)]);
    assert_eq!(queue.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 2);
    assert!(queue.completed(Some(&stream("s"))).unwrap().is_empty());
}

#[cfg(feature = "persistencekit")]
mod pk {
    use super::*;
    use crate::kit_job_support::{make_backend, make_kit};
    use persistence_kit::{BackendConfiguration, EstateConfiguration};
    use queuekit::backend::WatchHandler;
    use queuekit::{ArtifactRef, PersistenceKitBackend, QueueCheckpointStore, QueueError, SessionId};
    use std::any::Any;
    use std::sync::Arc;

    #[test]
    fn persistence_kit_purge_removes_the_oldest_done_jobs_before_the_cutoff() {
        assert_removes_the_oldest_before_the_cutoff(&make_backend());
    }

    #[test]
    fn persistence_kit_purge_is_bounded_and_idempotent() {
        assert_bounded_and_idempotent(&make_backend());
    }

    #[test]
    fn persistence_kit_purge_orders_tied_submit_times_by_logical_count_then_node() {
        assert_orders_tied_submit_times(&make_backend());
    }

    /// 901 done jobs, one more than the 900-id delete chunk (IN_LIST_CHUNK_SIZE,
    /// packages/kits/PersistenceKit/rust/src/in_list.rs:25): a single purge with
    /// limit 901 removes and counts every one.
    // slow: 901 jobs is the floor: one more than the 900-id delete IN_LIST_CHUNK_SIZE (packages/kits/PersistenceKit/rust/src/in_list.rs:25), which this test exists to cross.
    // Its cost is PersistenceKit InMemory (whole-state clone per transaction, inmemory.rs:813; linear IN-list checks per candidate row, inmemory.rs:2045), reported to that lane (QueueKit NOTE #9667).
    #[test]
    fn persistence_kit_purge_crosses_the_delete_chunk_boundary() {
        let backend = make_backend();
        let s = stream("s");
        let jobs: Vec<Job> = (0..901).map(|i| make_job(&format!("j{i:04}"), "s", 1 + i)).collect();
        backend.write_batch(&jobs).unwrap();
        let drained = backend.drain_available_for_stream(&s, 901).unwrap();
        assert_eq!(drained.len(), 901);
        assert_eq!(backend.complete_session(&drained[0].1, ObservationStatus::Done).unwrap(), 901);

        assert_eq!(backend.purge_completed(&s, P + 2000, 901).unwrap(), 901);
        assert!(completed_ids(&backend, "s").is_empty());
    }

    /// As the Filesystem case, plus a checkpoint row on "s" stamped before the
    /// cutoff: the purge leaves it readable.
    #[test]
    fn persistence_kit_purge_spares_new_cur_other_streams_and_checkpoints() {
        let queue = make_kit();
        let store = QueueCheckpointStore::new(&queue).unwrap();
        let id = JobId("checkpoint".into());
        let stamp = HLC { physical_time: P + 1, logical_count: 0, node_id: 1 };
        assert!(store.compare_and_swap(&id, &stream("s"), None, b"evidence", stamp).unwrap());

        assert_spares_new_cur_and_other_streams(queue.backend());
        assert_eq!(store.read(&id, &stream("s")).unwrap(), Some(b"evidence".to_vec()));
    }

    /// Implements only the required methods, so `purge_completed` is the
    /// trait default.
    struct DefaultOnly {
        inner: PersistenceKitBackend,
    }

    impl QueueBackend for DefaultOnly {
        fn write(&self, job: &Job) -> Result<(), QueueError> {
            self.inner.write(job)
        }
        fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
            self.inner.drain_available(limit)
        }
        fn complete(
            &self,
            job_id: &JobId,
            status: ObservationStatus,
            artifacts: Vec<ArtifactRef>,
        ) -> Result<(), QueueError> {
            self.inner.complete(job_id, status, artifacts)
        }
        fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
            self.inner.in_flight()
        }
        fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
            self.inner.completed(stream_id)
        }
        fn pending_count(&self) -> Result<usize, QueueError> {
            self.inner.pending_count()
        }
        fn drain_available_for_stream(
            &self,
            stream: &StreamId,
            limit: usize,
        ) -> Result<Vec<(Job, SessionId)>, QueueError> {
            self.inner.drain_available_for_stream(stream, limit)
        }
        fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
            self.inner.watch(handler)
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    /// The trait default removes nothing and returns 0 (B-10).
    #[test]
    fn default_purge_completed_removes_nothing() {
        let backend = DefaultOnly { inner: make_backend() };
        make_done(&backend, &[make_job("a", "s", 1)]);
        assert_eq!(backend.purge_completed(&stream("s"), CUTOFF, 10).unwrap(), 0);
        assert_eq!(completed_ids(&backend.inner, "s"), vec!["a"]);
    }

    /// Scenario 1 on a SQLite estate. Rust-only: the Swift test target has no
    /// SQLite storage (R-14 exception).
    #[test]
    fn sqlite_purge_removes_the_oldest_done_jobs_before_the_cutoff() {
        let dir = TempDir::new();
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
        assert_removes_the_oldest_before_the_cutoff(&PersistenceKitBackend::new(storage));
    }
}
