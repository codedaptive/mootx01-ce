// codechi:test rit
// dashed_job_id.rs — completion finds a job by its stored id, never by a
// file-name suffix.
//
// A job file is named "<hlc>-<stream>-<id>", and both the stream id and the job
// id may contain '-'. So "the file name ends in -<id>" does not mean "the job's
// id is <id>": stream "x" with id "a-b" and stream "x-a" with id "b" both end in
// "-a-b", and the first also ends in "-b". Each completion path reads a suffix
// candidate's bytes, decodes it, and retires it only when the stored id equals
// the requested id exactly. A candidate that does not decode, or whose stored id
// differs, is left in cur/ with no signal written.
//
// Success criteria (vectors T1 to T6 of the dashed-id contract):
//   T1. a dashed job id completes through complete_batch;
//   T2. a batch whose suffixes collide retires only the job whose stored id matches;
//   T3. a batch naming a suffix alone retires nothing when the stored id differs;
//   T4. a single complete naming a suffix alone fails with JobNotFound and moves nothing;
//   T5. a single complete for each id of a collision retires only that job;
//   T6. a batch naming the same id twice retires and counts its job once.

use queuekit::{
    filename_for_job, FilesystemBackend, JobId, ObservationStatus, QueueBackend, QueueError,
};

use crate::filesystem_support::{make_backend, named_job, names_in, write_and_claim, TempDir};

/// "<stream>/<id>" for every job the backend reports in flight.
fn in_flight_keys(backend: &FilesystemBackend) -> Vec<String> {
    backend
        .in_flight()
        .expect("in_flight")
        .iter()
        .map(|job| format!("{}/{}", job.stream_id.0, job.id.0))
        .collect()
}

#[test]
fn complete_batch_completes_job_with_dashed_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("s", "a-b", 1, b"");
    write_and_claim(&backend, std::slice::from_ref(&job));

    let completed = backend
        .complete_batch(&[(JobId("a-b".to_string()), ObservationStatus::Done)])
        .expect("complete_batch");

    assert_eq!(completed, 1, "a-b must complete by its stored id");
    assert!(names_in(&dir.cur()).is_empty(), "cur/ must be empty");
    assert!(
        names_in(&dir.done()).contains(&filename_for_job(&job)),
        "the job file must be in done/"
    );
    assert!(
        dir.done().join("a-b.signal").is_file(),
        "done/a-b.signal must exist"
    );
}

#[test]
fn complete_batch_counts_duplicate_id_once() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("x", "a-b", 1, b"");
    write_and_claim(&backend, std::slice::from_ref(&job));

    let completed = backend
        .complete_batch(&[
            (job.id.clone(), ObservationStatus::Done),
            (job.id.clone(), ObservationStatus::Done),
        ])
        .expect("complete_batch");

    assert_eq!(completed, 1, "the duplicate id must count once");
    let mut expected = vec![filename_for_job(&job), "a-b.signal".to_string()];
    expected.sort();
    assert_eq!(
        names_in(&dir.done()),
        expected,
        "done/ must hold exactly one job file and one a-b.signal"
    );
    assert!(names_in(&dir.cur()).is_empty(), "cur/ must be empty");
}

#[test]
fn complete_batch_skips_same_suffix_of_another_stream() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let x_ab = named_job("x", "a-b", 1, b"");
    let xa_b = named_job("x-a", "b", 2, b"");
    write_and_claim(&backend, &[x_ab.clone(), xa_b.clone()]);

    let first = backend
        .complete_batch(&[(JobId("b".to_string()), ObservationStatus::Done)])
        .expect("complete_batch b");

    assert_eq!(first, 1, "b must complete the x-a job");
    assert_eq!(
        names_in(&dir.cur()),
        vec![filename_for_job(&x_ab)],
        "only the x/a-b job may remain in cur/"
    );
    assert_eq!(
        in_flight_keys(&backend),
        vec!["x/a-b".to_string()],
        "the in-flight listing must be exactly x/a-b"
    );
    assert!(
        names_in(&dir.done()).contains(&filename_for_job(&xa_b)),
        "the x-a job file must be in done/"
    );

    let second = backend
        .complete_batch(&[(JobId("a-b".to_string()), ObservationStatus::Done)])
        .expect("complete_batch a-b");

    assert_eq!(second, 1, "a-b must complete the x job");
    assert!(names_in(&dir.cur()).is_empty(), "cur/ must be empty");
    assert!(
        names_in(&dir.done()).contains(&filename_for_job(&x_ab)),
        "the x/a-b job file must be in done/"
    );
    assert!(dir.done().join("b.signal").is_file(), "done/b.signal must exist");
    assert!(dir.done().join("a-b.signal").is_file(), "done/a-b.signal must exist");
}

#[test]
fn complete_batch_ignores_suffix_that_is_not_the_stored_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("x", "a-b", 1, b"");
    write_and_claim(&backend, std::slice::from_ref(&job));

    let completed = backend
        .complete_batch(&[(JobId("b".to_string()), ObservationStatus::Done)])
        .expect("complete_batch");

    assert_eq!(
        completed, 0,
        "a suffix match whose stored id differs must complete nothing"
    );
    assert_eq!(
        names_in(&dir.cur()),
        vec![filename_for_job(&job)],
        "the job must stay in cur/"
    );
    assert!(names_in(&dir.done()).is_empty(), "done/ must stay empty");
    assert!(
        !dir.done().join("b.signal").exists(),
        "no signal may be written for b"
    );
}

#[test]
fn complete_throws_job_not_found_for_suffix_only() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("x", "a-b", 1, b"");
    write_and_claim(&backend, std::slice::from_ref(&job));

    let result = backend.complete(&JobId("b".to_string()), ObservationStatus::Done, Vec::new());

    assert!(
        matches!(&result, Err(QueueError::JobNotFound(id)) if id == "b"),
        "complete(b) must fail with JobNotFound(\"b\"), got {result:?}"
    );
    assert_eq!(
        names_in(&dir.cur()),
        vec![filename_for_job(&job)],
        "the job must stay in cur/"
    );
    assert!(names_in(&dir.done()).is_empty(), "done/ must stay empty");
    assert!(
        !dir.done().join("b.signal").exists(),
        "no signal may be written for b"
    );
}

#[test]
fn complete_routes_colliding_suffix_by_stored_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let x_ab = named_job("x", "a-b", 1, b"");
    let xa_b = named_job("x-a", "b", 2, b"");
    write_and_claim(&backend, &[x_ab.clone(), xa_b.clone()]);

    backend
        .complete(&JobId("b".to_string()), ObservationStatus::Done, Vec::new())
        .expect("complete b");

    assert_eq!(
        names_in(&dir.cur()),
        vec![filename_for_job(&x_ab)],
        "complete(b) must retire only the x-a job"
    );
    assert!(
        names_in(&dir.done()).contains(&filename_for_job(&xa_b)),
        "the x-a job file must be in done/"
    );

    backend
        .complete(&JobId("a-b".to_string()), ObservationStatus::Done, Vec::new())
        .expect("complete a-b");

    assert!(names_in(&dir.cur()).is_empty(), "cur/ must be empty");
    assert!(
        names_in(&dir.done()).contains(&filename_for_job(&x_ab)),
        "the x/a-b job file must be in done/"
    );
    assert!(dir.done().join("b.signal").is_file(), "done/b.signal must exist");
    assert!(dir.done().join("a-b.signal").is_file(), "done/a-b.signal must exist");
}
