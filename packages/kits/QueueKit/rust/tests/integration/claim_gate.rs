// codechi:test zit
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use queuekit::{FilesystemBackend, Job, JobId, QueueBackend, QueueClaimGate, QueueKit, StreamId, HLC};

struct Gate {
    open: AtomicBool,
    asked: AtomicUsize,
}

impl QueueClaimGate for Gate {
    fn may_claim(&self) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.open.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Copy, Debug)]
enum Drain {
    Backend,
    BackendForStream,
    Facade,
    FacadeForStream,
}

const DRAINS: [Drain; 4] = [Drain::Backend, Drain::BackendForStream, Drain::Facade, Drain::FacadeForStream];

fn submit<B: QueueBackend>(kit: &QueueKit<B>) {
    for (index, id) in ["job1", "job2", "job3"].iter().enumerate() {
        kit.send(&Job {
            id: JobId((*id).into()),
            stream_id: StreamId("s".into()),
            submitted_at: HLC::new(index as i64 + 1, 0, 1),
            priority: 50,
            payload: Vec::new(),
            extensions: serde_json::Map::new(),
        })
        .unwrap();
    }
}

fn drain<B: QueueBackend>(kit: &QueueKit<B>, how: Drain) -> Vec<String> {
    let stream = StreamId("s".into());
    match how {
        Drain::Backend => kit.backend().drain_available(10),
        Drain::BackendForStream => kit.backend().drain_available_for_stream(&stream, 10),
        Drain::Facade => kit.drain(10, 0.0),
        Drain::FacadeForStream => kit.drain_for_stream(&stream, 10, 0.0),
    }
    .unwrap()
    .into_iter()
    .map(|(job, _)| job.id.0)
    .collect()
}

fn check_gate_contract<B: QueueBackend>(make: &dyn Fn(Option<Arc<dyn QueueClaimGate>>) -> B) {
    let expected = vec!["job1", "job2", "job3"];
    for how in DRAINS {
        let ungated = QueueKit::new(make(None));
        submit(&ungated);
        assert_eq!(drain(&ungated, how), expected, "{how:?}: no gate");

        let gate = Arc::new(Gate { open: AtomicBool::new(false), asked: AtomicUsize::new(0) });
        let bound: Arc<dyn QueueClaimGate> = gate.clone();
        let kit = QueueKit::new(make(Some(bound)));
        submit(&kit);
        assert!(drain(&kit, how).is_empty(), "{how:?}: closed gate claims nothing");
        assert_eq!(kit.pending_count().unwrap(), 3, "{how:?}: closed gate leaves every job new");
        assert!(kit.in_flight().unwrap().is_empty(), "{how:?}: closed gate moves nothing in flight");
        assert_eq!(gate.asked.load(Ordering::SeqCst), 1, "{how:?}: asked once per refused drain");

        gate.open.store(true, Ordering::SeqCst);
        assert_eq!(drain(&kit, how), expected, "{how:?}: reopened gate claims in submit order");
        assert_eq!(gate.asked.load(Ordering::SeqCst), 2, "{how:?}: asked once per open drain");
    }
}

#[test]
fn filesystem_drains_ask_the_gate_once_before_claiming() {
    let root = std::env::temp_dir().join(format!("queuekit-claim-gate-{}", uuid::Uuid::new_v4()));
    check_gate_contract(&|gate| {
        let backend = FilesystemBackend::new(root.join(uuid::Uuid::new_v4().to_string()), 1).unwrap();
        match gate {
            Some(gate) => backend.with_claim_gate(gate),
            None => backend,
        }
    });
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(feature = "persistencekit")]
#[test]
fn persistence_drains_ask_the_gate_once_before_claiming() {
    use crate::kit_job_support::make_backend;

    check_gate_contract(&|gate| {
        let backend = make_backend();
        match gate {
            Some(gate) => backend.with_claim_gate(gate),
            None => backend,
        }
    });
}
