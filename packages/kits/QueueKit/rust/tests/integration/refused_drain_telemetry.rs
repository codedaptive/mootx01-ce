// codechi:test zit
use queuekit::{FilesystemBackend, QueueBackend, QueueClaimGate, QueueKit, StreamId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[path = "../../src/facade/tests/telemetry_capture.rs"]
mod telemetry_capture;
use telemetry_capture::{captured_from, emission_times};

#[test]
fn refused_drain_reports_no_telemetry() {
    struct SwitchGate(AtomicBool);
    impl QueueClaimGate for SwitchGate {
        fn may_claim(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }
    let root = std::env::temp_dir().join(format!("queuekit-refused-drain-{}", uuid::Uuid::new_v4()));
    let gate = Arc::new(SwitchGate(AtomicBool::new(false)));
    let backend = FilesystemBackend::new(&root, 1).unwrap().with_claim_gate(gate.clone());
    let samples = captured_from("refused-drain", QueueKit::new(backend), |kit| {
        kit.drain(16, 1000.0).unwrap();
        kit.drain_for_stream(&StreamId("s".into()), 16, 1001.0).unwrap();
        gate.0.store(true, Ordering::SeqCst);
        kit.drain(16, 1002.0).unwrap();
    });
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(emission_times(&samples), vec![1002.0]);
}
