use std::path::Path;

use queuekit::{FilesystemBackend, JobId, ObservationStatus, QueueBackend, QueueError, SessionId};

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Done,
    Completed(usize),
    InFlight(Vec<String>),
    JobNotFound(String),
    BackendUnavailable,
    Other(String),
}

#[derive(Clone, Copy)]
pub enum Cur {
    Missing,
    RegularFile,
}

fn outcome<T>(result: Result<T, QueueError>, ok: impl FnOnce(T) -> Outcome) -> Outcome {
    match result {
        Ok(value) => ok(value),
        Err(QueueError::JobNotFound(id)) => Outcome::JobNotFound(id),
        Err(QueueError::BackendUnavailable(_)) => Outcome::BackendUnavailable,
        Err(other) => Outcome::Other(format!("{other:?}")),
    }
}

pub fn complete(backend: &FilesystemBackend) -> Outcome {
    outcome(backend.complete(&JobId("job1".into()), ObservationStatus::Done, Vec::new()), |()| Outcome::Done)
}

pub fn release(backend: &FilesystemBackend) -> Outcome {
    outcome(backend.release(&JobId("job1".into()), &SessionId("session".into())), |()| Outcome::Done)
}

pub fn complete_batch(backend: &FilesystemBackend) -> Outcome {
    outcome(backend.complete_batch(&[(JobId("job1".into()), ObservationStatus::Done)]), Outcome::Completed)
}

pub fn in_flight(backend: &FilesystemBackend) -> Outcome {
    outcome(backend.in_flight(), |jobs| Outcome::InFlight(jobs.into_iter().map(|job| job.id.0).collect()))
}

pub fn reclaim(backend: &FilesystemBackend) -> Outcome {
    outcome(backend.reclaim_in_flight(), Outcome::Completed)
}

pub fn backend_with_broken(root: &Path, directory: &str, state: Cur) -> FilesystemBackend {
    let backend = FilesystemBackend::new(root, 1).unwrap();
    std::fs::remove_dir(root.join(directory)).unwrap();
    if let Cur::RegularFile = state {
        std::fs::write(root.join(directory), b"not a directory").unwrap();
    }
    backend
}
