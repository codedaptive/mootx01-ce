// codechi:test zit
#[cfg(feature = "persistencekit")]
mod pk {
    use crate::kit_job_support::{make_job, make_kit};
    use queuekit::{HLC, JobId, ObservationStatus, QueueBackend, StreamId};
    use std::sync::{Arc, Barrier};

    #[test]
    fn live_jobs_are_cur_and_new_of_the_stream() {
        let kit = make_kit();
        let backend = kit.backend();
        let encode = StreamId("encode".to_string());
        let dreaming = StreamId("dreaming".to_string());

        backend.write(&make_job(1, "encode")).unwrap();
        backend.write(&make_job(2, "encode")).unwrap();
        backend.write(&make_job(3, "dreaming")).unwrap();
        backend.drain_available(100_000).unwrap();
        backend.write(&make_job(4, "encode")).unwrap();

        let mut ids: Vec<String> =
            backend.live_jobs(&encode).unwrap().into_iter().map(|j| j.id.0).collect();
        ids.sort();
        assert_eq!(ids, vec!["job-0001-encode", "job-0002-encode", "job-0004-encode"]);

        assert_eq!(kit.live_jobs(&encode).unwrap().len(), 3);
        assert_eq!(kit.live_jobs(&dreaming).unwrap().len(), 1);
    }

    #[test]
    fn live_jobs_are_exact_during_concurrent_moves() {
        let kit = Arc::new(make_kit());
        let stream = StreamId("encode".into());
        for seq in 1..=8 {
            kit.backend().write(&make_job(seq, "encode")).unwrap();
        }
        kit.backend().write(&make_job(9, "dreaming")).unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let mover_kit = Arc::clone(&kit);
        let mover_barrier = Arc::clone(&barrier);
        let mover = std::thread::spawn(move || {
            let stream = StreamId("encode".into());
            mover_barrier.wait();
            for _ in 0..1000 {
                for (job, session) in mover_kit.backend().drain_available_for_stream(&stream, 8).unwrap() {
                    mover_kit.backend().release(&job.id, &session).unwrap();
                }
            }
        });
        barrier.wait();
        for _ in 0..1000 {
            let mut ids: Vec<_> = kit.backend().live_jobs(&stream).unwrap().into_iter().map(|job| job.id.0).collect();
            ids.sort();
            assert_eq!(ids, vec!["job-0001-encode", "job-0002-encode", "job-0003-encode", "job-0004-encode",
                                 "job-0005-encode", "job-0006-encode", "job-0007-encode", "job-0008-encode"]);
        }
        mover.join().unwrap();
    }

    #[test]
    fn live_jobs_order_new_then_cur_by_claim_key() {
        let kit = make_kit();
        let backend = kit.backend();
        let stream = StreamId("encode".into());
        for (id, physical, logical, node) in [
            ("cur-late", 500, 0, 1), ("cur-node2", 400, 1, 2),
            ("cur-early", 100, 0, 1), ("cur-node1", 400, 1, 1),
            ("cur-logical0", 400, 0, 9), ("done", 50, 0, 1),
        ] {
            let mut job = make_job(1, "encode");
            job.id = JobId(id.into());
            job.submitted_at = HLC::new(physical, logical, node);
            backend.write(&job).unwrap();
        }
        backend.drain_available_for_stream(&stream, 10).unwrap();
        backend.complete(&JobId("done".into()), ObservationStatus::Done, vec![]).unwrap();
        for (id, physical, logical, node) in [
            ("new-node2", 300, 1, 2), ("new-logical0", 300, 0, 9),
            ("new-node1", 300, 1, 1), ("new-early", 200, 0, 1),
        ] {
            let mut job = make_job(1, "encode");
            job.id = JobId(id.into());
            job.submitted_at = HLC::new(physical, logical, node);
            backend.write(&job).unwrap();
        }
        backend.write(&make_job(9, "dreaming")).unwrap();

        let ids: Vec<_> = backend.live_jobs(&stream).unwrap().into_iter().map(|job| job.id.0).collect();
        assert_eq!(ids, vec!["new-early", "new-logical0", "new-node1", "new-node2",
                             "cur-early", "cur-logical0", "cur-node1", "cur-node2", "cur-late"]);
    }
}
