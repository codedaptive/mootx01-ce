// codechi:test zit
use queuekit::job::ObservationStatus;
use queuekit::{Job, QueueBackend};

use crate::filesystem_support::indexed_job;
use crate::kit_job_support::make_backend;

#[test]
fn jobs_claim_in_bounded_passes_in_hlc_order() {
    let backend = make_backend();
    let limit = 901;
    let jobs: Vec<Job> = (0..1_803u64).rev().map(|i| indexed_job(i, "encode")).collect();
    backend.write_batch(&jobs).expect("write_batch");

    let mut seen: Vec<i64> = Vec::new();
    let mut passes = 0;
    loop {
        let batch = backend.drain_available(limit).expect("claim");
        if batch.is_empty() {
            break;
        }
        passes += 1;
        assert!(batch.len() <= limit);
        seen.extend(batch.iter().map(|(j, _)| j.submitted_at.physical_time));
        backend
            .complete_session(&batch[0].1, ObservationStatus::Done)
            .expect("complete_session");
    }
    assert_eq!(passes, 3);
    assert_eq!(seen.len(), 1_803);
    let mut sorted = seen.clone();
    sorted.sort();
    assert_eq!(seen, sorted);
    assert_eq!(backend.pending_count().unwrap(), 0);
    assert_eq!(backend.in_flight_count().unwrap(), 0);
}
