// codechi:test zit
use queuekit::{FilesystemBackend, Job, JobId, ObservationStatus, QueueError, QueueKit, SessionId};

use crate::filesystem_support::named_job;

fn ids(jobs: Vec<Job>) -> Vec<String> {
    jobs.into_iter().map(|job| job.id.0).collect()
}

fn identity(job: &Job) -> (String, String, i64, i32, i32) {
    let at = &job.submitted_at;
    (job.id.0.clone(), job.stream_id.0.clone(), at.physical_time, at.logical_count, at.node_id)
}

fn refused_as_not_found(result: Result<(), QueueError>, id: &str) -> bool {
    matches!(result, Err(QueueError::JobNotFound(ref missing)) if missing == id)
}

#[test]
fn filesystem_release_returns_the_claimed_file_to_new() {
    let root = std::env::temp_dir().join(format!("queuekit-release-{}", uuid::Uuid::new_v4()));
    let kit = QueueKit::new(FilesystemBackend::new(&root, 1).unwrap());
    for (index, id) in ["job1", "job2", "job3"].iter().enumerate() {
        kit.send(&named_job("s", id, index as i64 + 1, b"")).unwrap();
    }
    assert!(refused_as_not_found(
        kit.release(&JobId("job1".into()), &SessionId("session".into())), "job1"
    ));
    assert_eq!(kit.pending_count().unwrap(), 3);
    assert!(kit.in_flight().unwrap().is_empty());
    assert!(kit.completed(None).unwrap().is_empty());
    let claimed = kit.drain(10, 0.0).unwrap();
    let session = claimed[0].1.clone();

    assert!(refused_as_not_found(kit.release(&JobId("job9".into()), &session), "job9"));
    assert_eq!(kit.pending_count().unwrap(), 0);
    assert_eq!(ids(kit.in_flight().unwrap()), vec!["job1", "job2", "job3"]);

    kit.release(&JobId("job1".into()), &session).unwrap();
    assert_eq!(kit.pending_count().unwrap(), 1);
    assert_eq!(ids(kit.in_flight().unwrap()), vec!["job2", "job3"]);
    assert_eq!(std::fs::read_dir(root.join("done")).unwrap().count(), 0);

    let reclaimed = kit.drain(10, 0.0).unwrap();
    let reclaimed: Vec<_> = reclaimed.iter().map(|(job, _)| identity(job)).collect();
    assert_eq!(reclaimed, vec![("job1".to_string(), "s".to_string(), 1, 0, 1)]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn filesystem_release_refuses_released_or_completed() {
    for (state, pending, completed) in [("released", 2, vec![]), ("done", 1, vec!["job1"])] {
        let root = std::env::temp_dir().join(format!("queuekit-release-{}", uuid::Uuid::new_v4()));
        let kit = QueueKit::new(FilesystemBackend::new(&root, 1).unwrap());
        kit.send(&named_job("s", "job1", 1, b"")).unwrap();
        kit.send(&named_job("s", "job2", 2, b"")).unwrap();
        let session = kit.drain(1, 0.0).unwrap()[0].1.clone();
        let id = JobId("job1".into());
        if state == "released" {
            kit.release(&id, &session).unwrap();
        } else {
            kit.reply(&id, ObservationStatus::Done, Vec::new()).unwrap();
        }
        assert_eq!(kit.pending_count().unwrap(), pending, "{state}");
        assert!(kit.in_flight().unwrap().is_empty(), "{state}");
        assert_eq!(ids(kit.completed(None).unwrap()), completed, "{state}");
        assert!(refused_as_not_found(kit.release(&id, &session), "job1"), "{state}");
        assert_eq!(kit.pending_count().unwrap(), pending, "{state}");
        assert!(kit.in_flight().unwrap().is_empty(), "{state}");
        assert_eq!(ids(kit.completed(None).unwrap()), completed, "{state}");
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(feature = "persistencekit")]
mod pk {
    use super::*;
    use crate::kit_job_support::make_kit;
    use queuekit::{PersistenceKitBackend, QueueCheckpointStore, SessionId, StreamId, HLC};

    fn claimed_queue() -> (QueueKit<PersistenceKitBackend>, SessionId) {
        let kit = make_kit();
        for (index, id) in ["job1", "job2", "job3"].iter().enumerate() {
            kit.send(&named_job("s", id, index as i64 + 1, b"")).unwrap();
        }
        let session = kit.drain(10, 0.0).unwrap()[0].1.clone();
        kit.send(&named_job("s", "job4", 4, b"")).unwrap();
        (kit, session)
    }

    #[test]
    fn persistence_release_is_refused_unless_the_session_holds_the_job() {
        let rows: [(&str, &str, bool, Option<&str>, usize, Vec<&str>); 3] = [
            ("holder", "job1", true, None, 2, vec!["job2", "job3"]),
            ("wrong session", "job1", false, Some("job1"), 1, vec!["job1", "job2", "job3"]),
            ("never claimed", "job4", true, Some("job4"), 1, vec!["job1", "job2", "job3"]),
        ];
        for (name, id, holder, refused, pending, in_flight) in rows {
            let (kit, session) = claimed_queue();
            let session = if holder { session } else { SessionId("other-session".into()) };
            let result = kit.release(&JobId(id.into()), &session);
            match refused {
                None => assert!(result.is_ok(), "{name}: {result:?}"),
                Some(missing) => assert!(refused_as_not_found(result, missing), "{name}"),
            }
            assert_eq!(kit.pending_count().unwrap(), pending, "{name}");
            assert_eq!(ids(kit.in_flight().unwrap()), in_flight, "{name}");
            assert!(kit.completed(None).unwrap().is_empty(), "{name}");
        }
    }

    #[test]
    fn persistence_release_refuses_released_or_completed() {
        for (state, pending, completed) in [("released", 2, vec![]), ("done", 1, vec!["job1"])] {
            let (kit, session) = claimed_queue();
            let id = JobId("job1".into());
            if state == "released" {
                kit.release(&id, &session).unwrap();
            } else {
                kit.reply(&id, ObservationStatus::Done, Vec::new()).unwrap();
            }
            assert_eq!(kit.pending_count().unwrap(), pending, "{state}");
            assert_eq!(ids(kit.in_flight().unwrap()), vec!["job2", "job3"], "{state}");
            assert_eq!(ids(kit.completed(None).unwrap()), completed, "{state}");
            assert!(refused_as_not_found(kit.release(&id, &session), "job1"), "{state}");
            assert_eq!(kit.pending_count().unwrap(), pending, "{state}");
            assert_eq!(ids(kit.in_flight().unwrap()), vec!["job2", "job3"], "{state}");
            assert_eq!(ids(kit.completed(None).unwrap()), completed, "{state}");
        }
    }

    #[test]
    fn persistence_released_job_is_claimed_again_in_original_order() {
        let (kit, session) = claimed_queue();
        kit.release(&JobId("job1".into()), &session).unwrap();
        let reclaimed: Vec<_> = kit.drain(10, 0.0).unwrap().iter().map(|(job, _)| identity(job)).collect();
        assert_eq!(
            reclaimed,
            vec![("job1".to_string(), "s".to_string(), 1, 0, 1), ("job4".to_string(), "s".to_string(), 4, 0, 1)]
        );
        assert!(kit.completed(None).unwrap().is_empty());
    }

    #[test]
    fn persistence_release_keeps_the_checkpoint_for_the_next_claim() {
        let (kit, session) = claimed_queue();
        let store = QueueCheckpointStore::new(&kit).unwrap();
        let id = JobId("job1".into());
        let stream = StreamId("s".into());
        assert!(store.compare_and_swap(&id, &stream, None, b"progress", HLC::new(10, 0, 1)).unwrap());

        kit.release(&id, &session).unwrap();
        let reclaimed = kit.drain(10, 0.0).unwrap();
        assert_eq!(ids(reclaimed.into_iter().map(|(job, _)| job).collect()), vec!["job1", "job4"]);
        assert_eq!(store.read(&id, &stream).unwrap(), Some(b"progress".to_vec()));
    }
}
