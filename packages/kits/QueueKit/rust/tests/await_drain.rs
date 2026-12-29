// codechi:test rit
// await_drain.rs — tests for the await-empty latch.
// `QueueBackend::await_drain(...)` blocks until both maildir frontiers
// (pending `new/` plus `claim/` mid-claim, and in-flight `cur/`) are clear,
// returns promptly on an already-empty queue, and times out rather than
// hanging when work never completes. Also covers `pending_count()`, the depth
// probe await_drain reads.

use std::sync::Arc;
use std::time::{Duration, Instant};

use queuekit::{ObservationStatus, QueueBackend, QueueError, StreamId};

use crate::filesystem_support::{dir_backend, tagged_job, tagged_stream_job};

// Returns promptly on an already-empty queue: the first poll sees zero/zero
// and returns without sleeping or timing out.
#[test]
fn await_drain_returns_promptly_when_already_empty() {
    let (backend, _dir) = dir_backend();
    let start = Instant::now();
    backend
        .await_drain(Duration::from_millis(20), Duration::from_secs(30))
        .expect("empty queue must drain promptly");
    // Far below the 20 ms poll interval: it returned on the first probe.
    assert!(start.elapsed() < Duration::from_millis(15));
}

// pending_count reflects the pending frontier (new/, plus claim/ mid-claim); zero after every job is completed.
#[test]
fn pending_count_tracks_new_frontier() {
    let (backend, _dir) = dir_backend();
    assert_eq!(backend.pending_count().unwrap(), 0);
    backend.write(&tagged_job("a")).unwrap();
    backend.write(&tagged_job("b")).unwrap();
    assert_eq!(backend.pending_count().unwrap(), 2);
    // Claiming moves new/ → cur/, so pending drops to zero while in_flight=2.
    let batch = backend.drain_available(100_000).unwrap();
    assert_eq!(backend.pending_count().unwrap(), 0);
    assert_eq!(backend.in_flight().unwrap().len(), 2);
    for (job, _) in &batch {
        backend.complete(&job.id, ObservationStatus::Done, vec![]).unwrap();
    }
    assert_eq!(backend.in_flight().unwrap().len(), 0);
}

// Releases only after the last job is drained AND completed: a concurrent
// worker drains both and replies terminal so they move new/ → cur/ → done/.
// await_drain must not release until both completions have landed.
#[test]
fn await_drain_releases_after_full_processing() {
    let (backend, _dir) = dir_backend();
    let backend = Arc::new(backend);
    backend.write(&tagged_job("a")).unwrap();
    backend.write(&tagged_job("b")).unwrap();

    let worker = {
        let b = Arc::clone(&backend);
        std::thread::spawn(move || {
            // Small stagger so await_drain observes a non-empty frontier first.
            std::thread::sleep(Duration::from_millis(30));
            let batch = b.drain_available(100_000).unwrap();
            for (job, _) in &batch {
                b.complete(&job.id, ObservationStatus::Done, vec![]).unwrap();
            }
        })
    };

    backend
        .await_drain(Duration::from_millis(20), Duration::from_secs(30))
        .expect("await_drain must release after full processing");
    worker.join().unwrap();

    // Post-condition: both frontiers empty, both jobs in done/.
    assert_eq!(backend.in_flight().unwrap().len(), 0);
    assert_eq!(backend.pending_count().unwrap(), 0);
    assert_eq!(backend.completed(None).unwrap().len(), 2);
}

// Does NOT release while a job is claimed but not completed: an unreplied
// in-flight job counts as "not yet drained", so await_drain times out.
#[test]
fn await_drain_blocks_while_in_flight() {
    let (backend, _dir) = dir_backend();
    backend.write(&tagged_job("a")).unwrap();
    // Claim (new/ → cur/) but never complete — it stays in-flight.
    let _ = backend.drain_available(100_000).unwrap();
    assert_eq!(backend.in_flight().unwrap().len(), 1);

    let result = backend.await_drain(
        Duration::from_millis(10), Duration::from_millis(120));
    match result {
        Err(QueueError::DrainTimeout { pending, in_flight }) => {
            assert_eq!(pending, 0);
            assert_eq!(in_flight, 1);
        }
        other => panic!("expected DrainTimeout, got {other:?}"),
    }
}

// On a SHARED queue carrying more than one stream,
// `await_drain_for_stream(target)` must release once the TARGET stream is
// clear and must NOT block on other streams' pending jobs (e.g. `dreaming`
// enqueued on recall) that a stream-scoped drainer never processes. The
// GLOBAL `await_drain` waits on them and returns `DrainTimeout`.
#[test]
fn await_drain_for_stream_ignores_other_streams() {
    let (backend, _dir) = dir_backend();
    // One encode job + two dreaming jobs on the same (shared) queue.
    backend.write(&tagged_stream_job("encode", "e")).unwrap();
    backend.write(&tagged_stream_job("dreaming", "d1")).unwrap();
    backend.write(&tagged_stream_job("dreaming", "d2")).unwrap();

    // Drain + complete ONLY the encode stream.
    let batch = backend
        .drain_available_for_stream(&StreamId("encode".to_string()), 100_000)
        .unwrap();
    assert_eq!(batch.len(), 1, "only the encode job is claimed");
    for (job, _) in &batch {
        backend.complete(&job.id, ObservationStatus::Done, vec![]).unwrap();
    }

    // The encode stream is clear; dreaming still has 2 pending. The
    // stream-scoped barrier must release promptly anyway.
    let start = Instant::now();
    backend
        .await_drain_for_stream(
            &StreamId("encode".to_string()),
            Duration::from_millis(20),
            Duration::from_secs(5),
        )
        .expect("encode barrier must release despite pending dreaming jobs");
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "stream-scoped barrier must not wait out the timeout"
    );

    // Contrast: the GLOBAL barrier times out, because the dreaming jobs are
    // still pending; the stream-scoped barrier above does not wait on them.
    match backend.await_drain(Duration::from_millis(10), Duration::from_millis(120)) {
        Err(QueueError::DrainTimeout { pending, .. }) => assert_eq!(pending, 2),
        other => panic!("global await_drain should time out on dreaming; got {other:?}"),
    }
}

// Times out rather than hanging when pending never clears (no worker drains).
#[test]
fn await_drain_times_out_on_stuck_pending() {
    let (backend, _dir) = dir_backend();
    backend.write(&tagged_job("a")).unwrap();
    let result = backend.await_drain(
        Duration::from_millis(10), Duration::from_millis(100));
    match result {
        Err(QueueError::DrainTimeout { pending, in_flight }) => {
            assert_eq!(pending, 1);
            assert_eq!(in_flight, 0);
        }
        other => panic!("expected DrainTimeout, got {other:?}"),
    }
}

// Partial progress then a stall must STILL time out: completing one of three
// jobs resets the deadline once, but the remaining two never move, so the
// no-progress deadline fires. Proves progress-based ≠ never-times-out.
#[test]
fn await_drain_times_out_when_progress_stalls() {
    let (backend, _dir) = dir_backend();
    for tag in ["a", "b", "c"] {
        backend.write(&tagged_job(tag)).unwrap();
    }
    // Claim all three (new/ → cur/), complete exactly ONE, then stall.
    let batch = backend.drain_available(100_000).unwrap();
    backend
        .complete(&batch[0].0.id, ObservationStatus::Done, vec![])
        .unwrap();

    match backend.await_drain(Duration::from_millis(10), Duration::from_millis(150)) {
        Err(QueueError::DrainTimeout { pending, in_flight }) => {
            assert_eq!(pending, 0);
            assert_eq!(in_flight, 2);
        }
        other => panic!("expected DrainTimeout, got {other:?}"),
    }
}

/// Move the one file in `new/` into `claim/` under a claim-attempt name, the
/// state `claim_entry` leaves a job in between its two renames.
fn hold_in_claim(dir: &std::path::Path) {
    let new_dir = dir.join("new");
    let entry = std::fs::read_dir(&new_dir).unwrap().next().unwrap().unwrap().file_name();
    let entry = entry.to_str().unwrap().to_owned();
    std::fs::create_dir_all(dir.join("claim")).unwrap();
    std::fs::rename(
        new_dir.join(&entry),
        dir.join("claim").join(format!("{}-{entry}", "0".repeat(32))),
    )
    .unwrap();
}

// A job between the two claim renames sits in `claim/`, outside both `new/`
// and `cur/`. It is still outstanding: the pending frontier counts it, so a
// drain wait never reads the transit as a job finishing (no false progress,
// no early release).
#[test]
fn await_drain_counts_a_job_held_in_claim() {
    let (backend, dir) = dir_backend();
    backend.write(&tagged_job("a")).unwrap();
    hold_in_claim(&dir);
    assert_eq!(backend.pending_count().unwrap(), 1, "a job in claim/ is pending");
    assert_eq!(backend.pending_count_for_stream(&StreamId("encode".into())).unwrap(), 1);
    assert_eq!(backend.pending_count_for_stream(&StreamId("other".into())).unwrap(), 0);
    match backend.await_drain(Duration::from_millis(5), Duration::from_millis(50)) {
        Err(QueueError::DrainTimeout { pending, in_flight }) => {
            assert_eq!((pending, in_flight), (1, 0));
        }
        other => panic!("a job held in claim/ must keep the wait open, got {other:?}"),
    }
}

// An unreadable frontier is a read failure, never a zero (SPEC: a failed
// pending read is not reported as depth 0).
#[test]
#[cfg(unix)]
fn pending_count_fails_on_an_unreadable_claim_dir() {
    use std::os::unix::fs::PermissionsExt;
    let (backend, dir) = dir_backend();
    let claim = dir.join("claim");
    std::fs::create_dir_all(&claim).unwrap();
    std::fs::set_permissions(&claim, std::fs::Permissions::from_mode(0o000)).unwrap();
    let total = backend.pending_count();
    let stream = backend.pending_count_for_stream(&StreamId("encode".into()));
    std::fs::set_permissions(&claim, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(total, Err(QueueError::BackendUnavailable(_))), "{total:?}");
    assert!(matches!(stream, Err(QueueError::BackendUnavailable(_))), "{stream:?}");
}

// Every maildir directory is created at open; a frontier directory removed
// afterwards reads as empty, never as an error.
#[test]
fn pending_count_reads_a_missing_claim_dir_as_zero() {
    let (backend, dir) = dir_backend();
    backend.write(&tagged_job("a")).unwrap();
    std::fs::remove_dir_all(dir.join("claim")).unwrap();
    assert_eq!(backend.pending_count().unwrap(), 1);
    assert_eq!(backend.pending_count_for_stream(&StreamId("encode".into())).unwrap(), 1);
}
