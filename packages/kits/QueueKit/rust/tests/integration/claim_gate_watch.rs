use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use queuekit::{FilesystemBackend, Job, JobId, QueueBackend, QueueClaimGate, StreamId, HLC};

#[derive(Default)]
struct Gate {
    open: AtomicBool,
    calls: AtomicUsize,
}

impl QueueClaimGate for Gate {
    fn may_claim(&self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.open.load(Ordering::SeqCst)
    }
}

fn check_watch<B: QueueBackend + 'static>(backend: B, gate: Arc<Gate>) {
    let backend = Arc::new(backend);
    let expected = ["job1", "job2", "job3"];
    for (index, id) in expected.iter().enumerate() {
        backend.write(&Job {
            id: JobId((*id).into()),
            stream_id: StreamId("stream".into()),
            submitted_at: HLC::new(index as i64 + 1, 0, 1),
            priority: 50,
            payload: Vec::new(),
            extensions: serde_json::Map::new(),
        }).unwrap();
    }
    let received = Arc::new(Mutex::new(Vec::<String>::new()));
    let output = Arc::clone(&received);
    let watcher = Arc::clone(&backend);
    std::thread::spawn(move || {
        let _ = watcher.watch(Box::new(move |job, _| {
            output.lock().unwrap().push(job.id.0);
            Ok(())
        }));
    });

    let gate_deadline = Instant::now() + Duration::from_secs(5);
    while gate.calls.load(Ordering::SeqCst) < 2 && Instant::now() < gate_deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(gate.calls.load(Ordering::SeqCst) >= 2);
    assert!(received.lock().unwrap().is_empty());
    assert_eq!(backend.pending_count().unwrap(), 3);
    gate.open.store(true, Ordering::SeqCst);
    let deadline = Instant::now() + Duration::from_secs(5);
    while received.lock().unwrap().len() < 3 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(*received.lock().unwrap(), expected);
}

#[test]
fn filesystem_watch_retries_refused_claims_without_store_event() {
    let root = std::env::temp_dir().join(format!("queuekit-gate-{}", uuid::Uuid::new_v4()));
    let gate = Arc::new(Gate::default());
    let backend = FilesystemBackend::new(&root, 1).unwrap().with_claim_gate(gate.clone());
    check_watch(backend, gate);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(feature = "persistencekit")]
#[test]
fn persistence_watch_retries_refused_claims_without_store_event() {
    use crate::kit_job_support::make_backend;

    let gate = Arc::new(Gate::default());
    let backend = make_backend().with_claim_gate(gate.clone());
    check_watch(backend, gate);
}
