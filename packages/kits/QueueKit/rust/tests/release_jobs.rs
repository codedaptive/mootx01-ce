// codechi:test rit
// release_jobs.rs — Integration tests for PersistenceKitBackend::release_jobs
// and the QueueKit facade passthrough.
//
// Success criteria:
//   1. the named in-flight jobs return to "new" and are claimable again, in
//      their original claim order;
//   2. jobs not named stay in flight;
//   3. a completed ("done") job is never moved back;
//   4. a repeated release is a no-op (count 0);
//   5. the facade delegates to the PersistenceKit backend.

#![cfg(feature = "persistencekit")]

use crate::kit_job_support::{make_backend, make_job};
use queuekit::{Job, JobId, ObservationStatus, QueueBackend, QueueKit, StreamId};

#[test]
fn released_jobs_return_to_pending_and_reclaim_in_order() {
    let backend = make_backend();
    let encode = StreamId("encode".to_string());
    for seq in 1..=3 {
        backend.write(&make_job(seq, "encode")).unwrap();
    }
    assert_eq!(backend.drain_available_for_stream(&encode, 100_000).unwrap().len(), 3);

    let released = backend
        .release_jobs(&[make_job(3, "encode").id, make_job(1, "encode").id])
        .unwrap();
    assert_eq!(released, 2);
    assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 2);
    // The unnamed job is still in flight.
    assert_eq!(backend.in_flight().unwrap().len(), 1);

    let reclaimed = backend.drain_available_for_stream(&encode, 100_000).unwrap();
    let ids: Vec<_> = reclaimed.into_iter().map(|(job, _)| job.id.0).collect();
    assert_eq!(ids, vec!["job-0001-encode", "job-0003-encode"]);
}

#[test]
fn completed_jobs_are_never_released() {
    let backend = make_backend();
    let encode = StreamId("encode".to_string());
    let job = make_job(1, "encode");
    backend.write(&job).unwrap();
    backend.drain_available_for_stream(&encode, 100_000).unwrap();
    backend
        .complete(&job.id, ObservationStatus::Done, Vec::new())
        .unwrap();

    assert_eq!(backend.release_jobs(&[job.id.clone()]).unwrap(), 0);
    assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 0);
}

#[test]
fn a_repeated_release_is_a_no_op() {
    let backend = make_backend();
    let encode = StreamId("encode".to_string());
    let job = make_job(1, "encode");
    backend.write(&job).unwrap();
    backend.drain_available_for_stream(&encode, 100_000).unwrap();

    assert_eq!(backend.release_jobs(&[job.id.clone()]).unwrap(), 1);
    assert_eq!(backend.release_jobs(&[job.id.clone()]).unwrap(), 0);
    assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 1);
}

// slow: 501 jobs is the floor: one more than the 500-id RELEASE_CHUNK (rust/src/persistencekit/persistence_kit_backend_impl.rs:476), which this test exists to cross.
// Its cost is PersistenceKit InMemory (whole-state clone per transaction, inmemory.rs:813; linear IN-list checks per candidate row, inmemory.rs:2045), reported to that lane (QueueKit NOTE #9667).
#[test]
fn a_large_release_crosses_the_chunk_boundary() {
    let backend = make_backend();
    let encode = StreamId("encode".to_string());
    let jobs: Vec<Job> = (1..=501).map(|seq| make_job(seq, "encode")).collect();
    backend.write_batch(&jobs).unwrap();
    backend.drain_available_for_stream(&encode, 100_000).unwrap();

    let ids: Vec<JobId> = jobs.iter().map(|job| job.id.clone()).collect();
    assert_eq!(backend.release_jobs(&ids).unwrap(), 501);
    assert_eq!(backend.pending_count_for_stream(&encode).unwrap(), 501);
}

#[test]
fn facade_release_jobs_delegates_to_the_persistence_backend() {
    let backend: Box<dyn QueueBackend> = Box::new(make_backend());
    let queue = QueueKit::new(backend);
    let encode = StreamId("encode".to_string());
    let job = make_job(1, "encode");
    queue.send(&job).unwrap();
    queue.drain_for_stream(&encode, 100_000, 0.0).unwrap();

    assert_eq!(queue.release_jobs(&[job.id]).unwrap(), 1);
    assert_eq!(queue.pending_count_for_stream(&encode).unwrap(), 1);
}
