// codechi:test zit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use queuekit::{
    FilesystemBackend, Job, JobId, ObservationStatus, QueueClaimGate, QueueKit,
    StreamId, HLC,
};

struct Gate {
    open: AtomicBool,
}

impl QueueClaimGate for Gate {
    fn may_claim(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }
}

#[test]
fn await_drain_waits_until_a_refused_job_is_completed() {
    let root = std::env::temp_dir().join(format!("queuekit-await-gate-{}", uuid::Uuid::new_v4()));
    let gate = Arc::new(Gate { open: AtomicBool::new(false) });
    let kit = QueueKit::new(FilesystemBackend::new(&root, 1).unwrap().with_claim_gate(gate.clone()));
    let job = Job {
        id: JobId("job1".into()),
        stream_id: StreamId("stream".into()),
        submitted_at: HLC::new(1, 0, 1),
        priority: 50,
        payload: Vec::new(),
        extensions: serde_json::Map::new(),
    };
    kit.send(&job).unwrap();

    assert!(kit.drain(1, 0.0).unwrap().is_empty());
    std::thread::scope(|scope| {
        let waiter = scope.spawn(|| {
            kit.await_drain(Duration::from_millis(20), Duration::from_secs(60))
        });
        let mut finished_while_closed = false;
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(20));
            finished_while_closed |= waiter.is_finished();
        }

        gate.open.store(true, Ordering::SeqCst);
        let claimed = kit.drain(1, 0.0).unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].0.id, job.id);
        kit.reply(&job.id, ObservationStatus::Done, Vec::new()).unwrap();
        let result = waiter.join().unwrap();
        assert!(!finished_while_closed, "await_drain finished while the gate was closed");
        assert!(result.is_ok(), "await_drain failed: {result:?}");
    });
    std::fs::remove_dir_all(&root).unwrap();
}
