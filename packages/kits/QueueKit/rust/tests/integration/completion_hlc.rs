use std::path::Path;

use queuekit::{
    filename_for_job, FilesystemBackend, Job, JobId, ObservationStatus, QueueBackend, QueueError,
    StreamId,
};
use serde::Deserialize;
use substrate_types::hlc::{HLCGenerator, HLC};

use crate::filesystem_support::{write_and_claim, TempDir};

fn job(id: &str) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: StreamId("stream".to_string()),
        submitted_at: HLC::new(1, 0, 7),
        priority: 50,
        payload: Vec::new(),
        extensions: serde_json::Map::new(),
    }
}

#[derive(Deserialize)]
struct SignalStamp {
    completed_at: WireHlc,
}

#[derive(Deserialize)]
struct WireHlc {
    physical_time: i64,
    logical_count: i32,
    node_id: i32,
}

fn completed_at(root: &Path, job: &Job) -> HLC {
    let bytes = std::fs::read(root.join("done").join(format!("{}.signal", job.id.0)))
        .expect("read signal");
    let signal: SignalStamp = serde_json::from_slice(&bytes).expect("decode signal");
    HLC::new(signal.completed_at.physical_time, signal.completed_at.logical_count, signal.completed_at.node_id)
}

fn assert_unfinished(root: &Path, job: &Job) {
    assert!(!root.join("done").join(format!("{}.signal", job.id.0)).exists());
    assert!(root.join("cur").join(filename_for_job(job)).is_file());
    assert_eq!(std::fs::read_dir(root.join("tmp")).expect("read tmp").count(), 0);
}

#[test]
fn complete_carries_counter_into_next_millisecond() {
    let dir = TempDir::new();
    let backend = FilesystemBackend::with_hlc_generator(
        &dir.path, HLCGenerator::with_state(7, 4_102_444_800_000, i32::MAX),
    ).expect("create backend");
    let a = job("a");
    write_and_claim(&backend, std::slice::from_ref(&a));

    backend.complete(&a.id, ObservationStatus::Done, Vec::new()).expect("complete");

    assert_eq!(completed_at(&dir.path, &a), HLC::new(4_102_444_800_001, 0, 7));
}

#[test]
fn complete_refuses_exhausted_counter() {
    let dir = TempDir::new();
    let backend = FilesystemBackend::with_hlc_generator(
        &dir.path, HLCGenerator::with_state(7, i64::MAX, i32::MAX),
    ).expect("create backend");
    let a = job("a");
    write_and_claim(&backend, std::slice::from_ref(&a));

    assert!(matches!(backend.complete(&a.id, ObservationStatus::Done, Vec::new()), Err(QueueError::CounterExhausted)));
    assert_unfinished(&dir.path, &a);
    assert!(matches!(backend.complete(&a.id, ObservationStatus::Done, Vec::new()), Err(QueueError::CounterExhausted)));
    assert_unfinished(&dir.path, &a);
}

#[test]
fn complete_batch_carries_counter_into_next_millisecond() {
    let dir = TempDir::new();
    let backend = FilesystemBackend::with_hlc_generator(
        &dir.path, HLCGenerator::with_state(7, 4_102_444_800_000, i32::MAX - 1),
    ).expect("create backend");
    let a = job("a");
    let b = job("b");
    write_and_claim(&backend, &[a.clone(), b.clone()]);

    let result = backend.complete_batch(&[
        (a.id.clone(), ObservationStatus::Done),
        (b.id.clone(), ObservationStatus::Done),
    ]);

    assert_eq!(result.expect("complete batch"), 2);
    assert_eq!(completed_at(&dir.path, &a), HLC::new(4_102_444_800_000, i32::MAX, 7));
    assert_eq!(completed_at(&dir.path, &b), HLC::new(4_102_444_800_001, 0, 7));
}

#[test]
fn complete_batch_refuses_exhausted_counter_at_that_job() {
    let dir = TempDir::new();
    let backend = FilesystemBackend::with_hlc_generator(
        &dir.path, HLCGenerator::with_state(7, i64::MAX, i32::MAX - 1),
    ).expect("create backend");
    let a = job("a");
    let b = job("b");
    write_and_claim(&backend, &[a.clone(), b.clone()]);

    let result = backend.complete_batch(&[
        (a.id.clone(), ObservationStatus::Done),
        (b.id.clone(), ObservationStatus::Done),
    ]);

    assert!(matches!(result, Err(QueueError::CounterExhausted)));
    assert_eq!(completed_at(&dir.path, &a), HLC::new(i64::MAX, i32::MAX, 7));
    assert!(dir.path.join("done").join(filename_for_job(&a)).is_file());
    assert!(!dir.path.join("cur").join(filename_for_job(&a)).exists());
    assert_unfinished(&dir.path, &b);
    assert!(matches!(backend.complete_batch(&[(b.id.clone(), ObservationStatus::Done)]), Err(QueueError::CounterExhausted)));
    assert_unfinished(&dir.path, &b);
}
