// codechi:test rit
use super::*;

// ── C3: the latch propagates a failed pending count ────────────────────────

/// C3 (red until the latch propagates the count error). `reindex_required` over a queue
/// whose first pending count fails returns that error. It must not read the failure as
/// "no job pending", defer, and return `Ok`; and the manifest flag stays clear.
#[test]
fn latch_returns_the_pending_count_error_instead_of_deferring() {
    let storage = manifest_storage();
    let queue = QueueKit::new(FailingCountBackend::failing_on(1));

    let result = reindex_required(&queue, storage.as_ref(), NOW);
    let error = result.expect_err("a failed pending-count read must reach the caller");
    assert!(
        error.to_string().contains(PENDING_FAULT),
        "the latch must return the queue's own error; got {error}"
    );
    assert!(
        reindex_flag_rows(&storage).is_empty(),
        "the manifest flag must stay clear when the count failed"
    );
}

/// C3, the read-back. The first pending count succeeds (0, an empty stream), the latch
/// sends its marker, and the post-send read-back count fails. The latch returns that
/// error; it must not read the failed read-back as "the send did not take", print the
/// deferral line and return `Ok`. The manifest flag stays clear.
#[test]
fn latch_returns_the_read_back_count_error_instead_of_deferring() {
    let storage = manifest_storage();
    let queue = QueueKit::new(FailingCountBackend::failing_on(2));

    let result = reindex_required(&queue, storage.as_ref(), NOW);
    let error = result.expect_err("a failed read-back count must reach the caller");
    assert!(
        error.to_string().contains(PENDING_FAULT),
        "the latch must return the queue's own read-back error; got {error}"
    );
    // The fault fired on the read-back: two stream counts were made, and the marker the
    // latch sent between them is in the queue.
    assert_eq!(queue.backend().calls.load(Ordering::SeqCst), 2, "first count, then the read-back");
    assert_eq!(
        queue.backend().inner.pending_count().expect("count the real queue"),
        1,
        "the latch sent its marker before the read-back"
    );
    assert!(
        reindex_flag_rows(&storage).is_empty(),
        "the manifest flag must stay clear when the read-back failed"
    );
}
