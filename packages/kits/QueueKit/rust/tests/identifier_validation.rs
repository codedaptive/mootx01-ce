// codechi:test rit
// Identifier validation tests.
//
// A stream_id or job id containing path separators, "." / "..", or ASCII
// control characters must be rejected before any filesystem path is
// constructed.

use queuekit::{JobId, ObservationStatus, QueueBackend};

use crate::filesystem_support::{make_backend, named_job, TempDir};

#[test]
fn rejects_dotdot_stream_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("..", "abc123", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject '..' stream_id"
    );
}

#[test]
fn rejects_dotdot_job_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("encode", "..", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject '..' job_id"
    );
}

#[test]
fn rejects_forward_slash_in_stream_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("evil/stream", "abc123", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject '/' in stream_id"
    );
}

#[test]
fn rejects_backslash_in_job_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("encode", "bad\\id", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject '\\' in job_id"
    );
}

#[test]
fn rejects_absolute_path_as_stream_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("/etc/passwd", "abc123", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject absolute path as stream_id"
    );
}

#[test]
fn rejects_control_character_in_job_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("encode", "bad\x01id", 1_700_000_000_000, b"");
    assert!(
        backend.write(&job).is_err(),
        "write must reject control character in job_id"
    );
}

// ---------------------------------------------------------------------------
// complete() — rejection tests
// ---------------------------------------------------------------------------

#[test]
fn rejects_dotdot_job_id_on_complete() {
    // complete() constructs a signal file path from the job id;
    // ".." would escape done/.
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let result = backend.complete(
        &JobId("..".to_string()),
        ObservationStatus::Done,
        Vec::new(),
    );
    assert!(
        result.is_err(),
        "complete must reject '..' job_id"
    );
}

#[test]
fn rejects_forward_slash_job_id_on_complete() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let result = backend.complete(
        &JobId("a/b".to_string()),
        ObservationStatus::Done,
        Vec::new(),
    );
    assert!(
        result.is_err(),
        "complete must reject '/' in job_id"
    );
}

#[test]
fn accepts_hex_job_id_and_kebab_stream_id() {
    let dir = TempDir::new();
    let backend = make_backend(&dir);
    let job = named_job("encode-corpus", "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4", 1_700_000_000_000, b"");
    backend.write(&job).expect("legitimate identifiers must not be rejected");
    let results = backend.drain_available(100_000).expect("drain");
    assert_eq!(results.len(), 1, "drained job count must be 1");
}
