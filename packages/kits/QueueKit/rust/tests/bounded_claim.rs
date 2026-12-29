// codechi:test rit
// Bounded claim: drain_available(limit) / drain_available_for_stream(stream, limit)
// take at most `limit` pending jobs, oldest HLC first, so a deep backlog is
// claimed in passes. A process that stops mid-backlog has claimed only the
// passes it ran; every other job is still "new".

use queuekit::{QueueBackend, StreamId};

use crate::filesystem_support::{indexed_job, make_dir};

#[cfg(feature = "persistencekit")]
mod pk {
    use super::*;
    use crate::kit_job_support::make_backend;
    use queuekit::Job;

    /// The stream-scoped claim honours the limit, takes the stream's oldest
    /// jobs, and leaves the other stream untouched.
    #[test]
    fn stream_claim_is_bounded_and_oldest_first() {
        let backend = make_backend();
        for i in 0..50u64 {
            backend
                .write(&indexed_job(i, if i % 2 == 0 { "a" } else { "b" }))
                .unwrap();
        }
        let a = StreamId("a".to_string());
        let first = backend.drain_available_for_stream(&a, 10).unwrap();
        assert_eq!(first.len(), 10);
        let times: Vec<i64> = first.iter().map(|(j, _)| j.submitted_at.physical_time).collect();
        let expected: Vec<i64> = (0..10).map(|i| 1_700_000_000_000 + i * 2).collect();
        assert_eq!(times, expected);
        assert!(first.iter().all(|(j, _)| j.stream_id == a));
        assert_eq!(backend.pending_count_for_stream(&a).unwrap(), 15);
        assert_eq!(
            backend.pending_count_for_stream(&StreamId("b".to_string())).unwrap(),
            25
        );
    }

    /// A process that stops after one pass has claimed one batch; the rest of
    /// the backlog is still "new", and reclaiming the batch returns it to new.
    #[test]
    fn stopped_process_loses_at_most_one_batch() {
        let backend = make_backend();
        let jobs: Vec<Job> = (0..30u64).map(|i| indexed_job(i, "encode")).collect();
        backend.write_batch(&jobs).unwrap();
        let held = backend.drain_available(10).unwrap();
        assert_eq!(held.len(), 10);
        // "Stop": nothing further runs. Only the held batch is in flight.
        assert_eq!(backend.in_flight_count().unwrap(), 10);
        assert_eq!(backend.pending_count().unwrap(), 20);
        let reclaimed = backend
            .reclaim_in_flight_for_stream(&StreamId("encode".to_string()))
            .unwrap();
        assert_eq!(reclaimed, 10);
        assert_eq!(backend.pending_count().unwrap(), 30);
    }

    /// A zero limit claims nothing.
    #[test]
    fn zero_limit_claims_nothing() {
        let backend = make_backend();
        backend.write(&indexed_job(1, "encode")).unwrap();
        assert!(backend.drain_available(0).unwrap().is_empty());
        assert_eq!(backend.pending_count().unwrap(), 1);
    }
}

mod fs_tests {
    use super::*;
    use queuekit::FilesystemBackend;

    /// The filesystem backend honours the limit in HLC (file name) order.
    #[test]
    fn filesystem_claim_is_bounded() {
        let path = make_dir("bounded");
        let backend = FilesystemBackend::new(&path, 1).unwrap();
        for i in 0..60u64 {
            backend.write(&indexed_job(i, "encode")).unwrap();
        }
        let first = backend.drain_available(25).unwrap();
        assert_eq!(first.len(), 25);
        let times: Vec<i64> = first.iter().map(|(j, _)| j.submitted_at.physical_time).collect();
        let expected: Vec<i64> = (0..25).map(|i| 1_700_000_000_000 + i).collect();
        assert_eq!(times, expected);
        assert_eq!(backend.pending_count().unwrap(), 35);
        let rest = backend
            .drain_available_for_stream(&StreamId("encode".to_string()), 100)
            .unwrap();
        assert_eq!(rest.len(), 35);
        assert_eq!(backend.pending_count().unwrap(), 0);
        let _ = std::fs::remove_dir_all(&path);
    }
}
