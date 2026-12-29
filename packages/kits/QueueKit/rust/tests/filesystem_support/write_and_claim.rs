use queuekit::{FilesystemBackend, Job, QueueBackend};

pub fn write_and_claim(backend: &FilesystemBackend, jobs: &[Job]) {
    for job in jobs {
        backend.write(job).expect("write job");
    }
    let claimed = backend
        .drain_available(100_000)
        .expect("claim jobs into cur/");
    assert_eq!(claimed.len(), jobs.len(), "every written job must be claimed");
}
