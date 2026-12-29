// codechi:test rit
// no_replace_publish.rs — every Filesystem publish rename is no-replace.
//
// A publish rename moves a file to a name that may already hold a file. The
// Filesystem backend publishes in these places: write and write_batch (into
// new/), complete and complete_batch (the done/ signal, then the done/ job
// file), the claim's second rename (into cur/), reclaim_in_flight (into new/),
// and the B-6 refusal move (into done/). Each publish refuses to replace an
// existing destination. The call returns QueueError::RenameFailed, the source
// stays where it was, and the occupant keeps its bytes.
//
// The one exception is the B-6 refusal move. An undecodable job file that a
// drain retires to done/, when done/ already holds that name, stays where it
// is, and the drain does not error.
//
// Each test seeds its occupant by writing the destination name directly, and
// each test has its own temp root. Every submitted_at is fixed, so a file name
// depends only on the stream and the id.

use std::path::Path;

use queuekit::job::decode_job;
use queuekit::{
    filename_for_job, FilesystemBackend, Job, JobId, ObservationStatus, QueueBackend, QueueError,
    StreamId,
};

use crate::filesystem_support::{make_backend, named_job, names_in, TempDir};

/// The bytes a seeded occupant file holds. A failed publish must leave these
/// exact bytes in place.
const OCCUPANT: &[u8] = b"occupant";

/// Write `job` and return the bytes of its file in new/, read before any claim
/// moves it. Later assertions compare the job's file against these bytes.
fn write_and_capture(backend: &FilesystemBackend, dir: &TempDir, job: &Job) -> Vec<u8> {
    backend.write(job).expect("write job");
    read(&dir.new_dir().join(filename_for_job(job)))
}

/// The bytes of `path`, panicking with the path when it cannot be read.
fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The name and bytes of the only file in `dir`. Fails unless there is exactly one.
fn sole_file(dir: &Path) -> (String, Vec<u8>) {
    let names = names_in(dir);
    assert_eq!(
        names.len(),
        1,
        "{} must hold exactly one entry, got {names:?}",
        dir.display()
    );
    let bytes = read(&dir.join(&names[0]));
    (names[0].clone(), bytes)
}

#[test]
fn second_write_of_same_file_name_throws_and_keeps_first() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job1 = named_job("x", "a-b", 1, b"first");
    let job2 = named_job("x-a", "b", 1, b"second");
    assert_eq!(
        filename_for_job(&job1),
        filename_for_job(&job2),
        "the two jobs must share a file name"
    );

    backend.write(&job1).expect("first write");
    let second = backend.write(&job2);

    assert!(
        matches!(&second, Err(QueueError::RenameFailed { .. })),
        "a second write of the same name must fail with RenameFailed, got {second:?}"
    );
    let (name, bytes) = sole_file(&dir.new_dir());
    assert_eq!(
        name,
        filename_for_job(&job1),
        "new/ must hold the first job's file"
    );
    let kept = decode_job(&bytes).expect("the kept file must decode");
    assert_eq!(kept.id, job1.id, "the kept file must be job1 by id");
    assert_eq!(
        kept.stream_id, job1.stream_id,
        "the kept file must be job1 by stream"
    );
    assert_eq!(
        kept.payload, job1.payload,
        "the kept file must be job1 by payload"
    );
    assert!(names_in(&dir.tmp()).is_empty(), "tmp/ must be empty");
}

#[test]
fn second_write_batch_of_same_file_name_throws_and_keeps_first() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job1 = named_job("x", "a-b", 1, b"first");
    let job2 = named_job("x-a", "b", 1, b"second");
    assert_eq!(
        filename_for_job(&job1),
        filename_for_job(&job2),
        "the two jobs must share a file name"
    );

    backend.write(&job1).expect("first write");
    let second = backend.write_batch(std::slice::from_ref(&job2));

    assert!(
        matches!(&second, Err(QueueError::RenameFailed { .. })),
        "a batch write of the same name must fail with RenameFailed, got {second:?}"
    );
    let (name, bytes) = sole_file(&dir.new_dir());
    assert_eq!(
        name,
        filename_for_job(&job1),
        "new/ must hold the first job's file"
    );
    let kept = decode_job(&bytes).expect("the kept file must decode");
    assert_eq!(kept.id, job1.id, "the kept file must be job1 by id");
    assert_eq!(
        kept.stream_id, job1.stream_id,
        "the kept file must be job1 by stream"
    );
    assert_eq!(
        kept.payload, job1.payload,
        "the kept file must be job1 by payload"
    );
    assert!(names_in(&dir.tmp()).is_empty(), "tmp/ must be empty");
}

#[test]
fn duplicate_signal_publish_throws_and_keeps_existing_signal() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let job_bytes = write_and_capture(&backend, &dir, &job);
    backend.drain_available(100_000).expect("claim into cur/");
    std::fs::write(dir.done().join("j.signal"), OCCUPANT).expect("seed done/j.signal");

    let result = backend.complete(&JobId("j".to_string()), ObservationStatus::Done, Vec::new());

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "complete onto an existing signal must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.done().join("j.signal")),
        OCCUPANT,
        "done/j.signal must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(filename_for_job(&job))),
        job_bytes,
        "the job must stay in cur/ with its bytes"
    );
    assert!(
        !dir.tmp().join("j.signal").exists(),
        "tmp/ must not keep the signal temp file"
    );
}

#[test]
fn duplicate_signal_publish_in_complete_batch_throws_and_keeps_existing_signal() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let job_bytes = write_and_capture(&backend, &dir, &job);
    backend.drain_available(100_000).expect("claim into cur/");
    std::fs::write(dir.done().join("j.signal"), OCCUPANT).expect("seed done/j.signal");

    let result = backend.complete_batch(&[(JobId("j".to_string()), ObservationStatus::Done)]);

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "complete_batch onto an existing signal must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.done().join("j.signal")),
        OCCUPANT,
        "done/j.signal must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(filename_for_job(&job))),
        job_bytes,
        "the job must stay in cur/ with its bytes"
    );
    assert!(
        !dir.tmp().join("j.signal").exists(),
        "tmp/ must not keep the signal temp file"
    );
}

#[test]
fn claim_onto_existing_cur_file_throws_and_keeps_both() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let name = filename_for_job(&job);
    let job_bytes = write_and_capture(&backend, &dir, &job);
    std::fs::write(dir.cur().join(&name), OCCUPANT).expect("seed cur/<name>");

    let result = backend.drain_available(100_000);

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "a claim onto an occupied cur/ name must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.cur().join(&name)),
        OCCUPANT,
        "cur/<name> must keep its occupant"
    );
    let (claim_name, claim_bytes) = sole_file(&dir.claim());
    assert!(
        claim_name.ends_with(&format!("-{name}")),
        "claim/ must hold <32hex>-<name>, got {claim_name}"
    );
    assert_eq!(
        claim_bytes, job_bytes,
        "the claimed job's bytes must be kept in claim/"
    );
}

#[test]
fn complete_onto_existing_done_file_throws_and_keeps_both() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let name = filename_for_job(&job);
    let job_bytes = write_and_capture(&backend, &dir, &job);
    backend.drain_available(100_000).expect("claim into cur/");
    std::fs::write(dir.done().join(&name), OCCUPANT).expect("seed done/<name>");

    let result = backend.complete(&JobId("j".to_string()), ObservationStatus::Done, Vec::new());

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "complete onto an occupied done/ name must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.done().join(&name)),
        OCCUPANT,
        "done/<name> must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(&name)),
        job_bytes,
        "the job must stay in cur/ with its bytes"
    );
    assert!(
        !dir.done().join("j.signal").exists(),
        "a refused job move must roll back its published signal"
    );
}

#[test]
fn complete_batch_onto_existing_done_file_throws_and_withdraws_signal() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let name = filename_for_job(&job);
    let job_bytes = write_and_capture(&backend, &dir, &job);
    backend.drain_available(100_000).expect("claim into cur/");
    std::fs::write(dir.done().join(&name), OCCUPANT).expect("seed done/<name>");

    let result = backend.complete_batch(&[(job.id.clone(), ObservationStatus::Done)]);

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "complete_batch onto an occupied done/ name must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.done().join(&name)),
        OCCUPANT,
        "done/<name> must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(&name)),
        job_bytes,
        "the job must stay in cur/ with its bytes"
    );
    assert!(
        !dir.done().join("j.signal").exists(),
        "a refused batch job move must withdraw its published signal"
    );
}

#[test]
fn stream_refused_file_onto_existing_done_file_stays_in_new_without_throwing() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let name = filename_for_job(&named_job("s", "j", 1, b"payload"));
    std::fs::write(dir.new_dir().join(&name), b"not json").expect("seed refused file in new/");
    std::fs::write(dir.done().join(&name), OCCUPANT).expect("seed done/<name>");

    let drained = backend.drain_available_for_stream(&StreamId("s".to_string()), 100_000);

    assert!(
        matches!(&drained, Ok(jobs) if jobs.is_empty()),
        "a refused stream file must not error or hand out a job, got {drained:?}"
    );
    assert_eq!(
        read(&dir.done().join(&name)),
        OCCUPANT,
        "done/<name> must keep its occupant"
    );
    assert_eq!(
        read(&dir.new_dir().join(&name)),
        b"not json",
        "the refused file must stay in new/"
    );
}

#[test]
fn reclaim_onto_existing_new_file_throws_and_keeps_both() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "j", 1, b"payload");
    let name = filename_for_job(&job);
    let job_bytes = write_and_capture(&backend, &dir, &job);
    backend.drain_available(100_000).expect("claim into cur/");
    std::fs::write(dir.new_dir().join(&name), OCCUPANT).expect("seed new/<name>");

    let result = backend.reclaim_in_flight();

    assert!(
        matches!(&result, Err(QueueError::RenameFailed { .. })),
        "reclaim onto an occupied new/ name must fail with RenameFailed, got {result:?}"
    );
    assert_eq!(
        read(&dir.new_dir().join(&name)),
        OCCUPANT,
        "new/<name> must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(&name)),
        job_bytes,
        "the in-flight job must stay in cur/ with its bytes"
    );
}

#[test]
fn refused_file_onto_existing_done_file_stays_without_throwing() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let name = filename_for_job(&named_job("s", "j", 1, b"payload"));
    std::fs::write(dir.new_dir().join(&name), b"not json").expect("seed refused file in new/");
    std::fs::write(dir.done().join(&name), OCCUPANT).expect("seed done/<name>");

    let drained = backend.drain_available(100_000);

    assert!(
        matches!(&drained, Ok(jobs) if jobs.is_empty()),
        "a refused file whose done/ move is refused must not error or hand out a job, got {drained:?}"
    );
    assert_eq!(
        read(&dir.done().join(&name)),
        OCCUPANT,
        "done/<name> must keep its occupant"
    );
    assert_eq!(
        read(&dir.cur().join(&name)),
        b"not json",
        "the refused file must stay in cur/"
    );
}
