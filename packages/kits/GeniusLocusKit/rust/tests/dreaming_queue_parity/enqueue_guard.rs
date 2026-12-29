// codechi:test zit
//! Scenarios 1 to 3: which recalls enqueue a dreaming job (external-origin
//! recall_scored surfacing two or more drawers) and which do not.

use super::support::{
    capture_drawers, external_recall_request, internal_recall_request, open_one, NOW_MS,
};

// ---------------------------------------------------------------------------
// Test 1 — External-origin recall_scored surfacing ≥ 2 drawers enqueues one job
// ---------------------------------------------------------------------------

#[test]
fn t6_r01_external_origin_recall_scored_surfacing_two_or_more_drawers_enqueues_one_dreaming_job() {
    let (mut coord, handle) = open_one();

    // Capture 3 drawers so recall has content to surface.
    let _captured_ids = capture_drawers(&mut coord, &handle, 3);

    // External-origin scored recall — the production MCP path (moot_memory_search).
    let result = coord
        .recall_scored(&handle, external_recall_request(), NOW_MS)
        .expect("recall_scored");
    let drawers: Vec<_> = result.hits.iter().filter_map(|h| h.drawer.clone()).collect();
    assert!(
        drawers.len() >= 2,
        "recall must surface ≥ 2 drawers for the dreaming guard to pass (got {})",
        drawers.len()
    );

    // The dreaming queue must have been lazily mounted and contain exactly 1 job.
    // Access via borrow_mut on the coordinator's internal dreaming_queues RefCell.
    // We use a second external recall to confirm count grows monotonically (2 recals → 2 jobs),
    // proving the first recall enqueued exactly 1 job before the second.
    let result2 = coord
        .recall_scored(&handle, external_recall_request(), NOW_MS + 1)
        .expect("second recall_scored");
    let drawers2: Vec<_> = result2.hits.iter().filter_map(|h| h.drawer.clone()).collect();
    assert!(
        drawers2.len() >= 2,
        "second recall must also surface ≥ 2 drawers (got {})",
        drawers2.len()
    );

    // Both recalls succeeded without propagating enqueue errors — the non-fatal
    // side-effect contract is met. The observable: count grew from 1 to 2.
    // We verify count=2 via the test-seam accessor (recall-driven dreaming: test-seam methods
    // follow the same #[cfg(any(test, ...))] pattern as inject_* seams).
    let pending = coord
        .dreaming_queue_pending_count(&handle)
        .expect("dreaming queue must be mounted after external recall");
    assert_eq!(
        pending, 2,
        "two external recalls with ≥ 2 drawers must enqueue two dreaming jobs (got {})",
        pending
    );
}

// ---------------------------------------------------------------------------
// Test 2 — Internal-origin recall_scored must not enqueue (B-10a)
// ---------------------------------------------------------------------------

#[test]
fn t6_r02_internal_origin_recall_scored_must_not_enqueue() {
    let (mut coord, handle) = open_one();
    let _captured_ids = capture_drawers(&mut coord, &handle, 3);

    // Internal-origin scored recall — dreaming daemon, standing signals, recipes, migration.
    // MUST NOT enqueue (B-10a): these are system reads, not external user actions.
    let result = coord
        .recall_scored(&handle, internal_recall_request(), NOW_MS)
        .expect("recall_scored internal");
    let drawers: Vec<_> = result.hits.iter().filter_map(|h| h.drawer.clone()).collect();
    assert!(
        drawers.len() >= 2,
        "precondition: ≥ 2 drawers must surface to confirm the guard would fire (got {})",
        drawers.len()
    );

    // The dreaming queue must NOT be mounted (guard fired before lazy-mount).
    assert!(
        !coord.dreaming_queue_is_mounted(&handle),
        "internal-origin recall_scored must NEVER mount or enqueue to the dreaming queue (B-10a)"
    );
}

#[test]
fn t6_r03_external_origin_recall_surfacing_fewer_than_two_drawers_enqueues_no_dreaming_job() {
    let (mut coord, handle) = open_one();
    let _captured_ids = capture_drawers(&mut coord, &handle, 1);

    let result = coord
        .recall_scored(&handle, external_recall_request(), NOW_MS)
        .expect("recall_scored");
    let drawers: Vec<_> = result.hits.iter().filter_map(|h| h.drawer.clone()).collect();
    assert!(
        drawers.len() <= 1,
        "estate has 1 drawer — recall must surface ≤ 1 (got {})",
        drawers.len()
    );
    assert_eq!(coord.dreaming_queue_pending_count(&handle).unwrap_or(0), 0);
}
