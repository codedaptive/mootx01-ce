// codechi:test zit
use std::sync::Arc;
use std::time::Duration;

use queuekit::{ObservationStatus, QueueBackend};

use crate::filesystem_support::{dir_backend, tagged_job};

#[test]
fn await_drain_progress_resets_deadline() {
    let (backend, _dir) = dir_backend();
    let backend = Arc::new(backend);
    for tag in ["a", "b", "c", "d"] {
        backend.write(&tagged_job(tag)).unwrap();
    }

    let worker = {
        let b = Arc::clone(&backend);
        std::thread::spawn(move || {
            let batch = b.drain_available(100_000).unwrap();
            for (job, _) in &batch {
                std::thread::sleep(Duration::from_millis(600));
                b.complete(&job.id, ObservationStatus::Done, vec![]).unwrap();
            }
        })
    };

    backend
        .await_drain(Duration::from_millis(10), Duration::from_secs(2))
        .expect("progressing drain must not false-time-out");
    worker.join().unwrap();
    assert_eq!(backend.completed(None).unwrap().len(), 4);
}
