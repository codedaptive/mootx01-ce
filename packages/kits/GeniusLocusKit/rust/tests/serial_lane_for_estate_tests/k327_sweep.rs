// codechi:test rit
// Vectors 4, 5 and 8 (K-327): the stale in-flight sweep on a lane minted by
// `for_estate`, with no live lease, with a live foreign holder, and with a
// same-estate sibling lane holding the lease.

use genius_locus_kit::{SchedulerNoopDispatcher, SerialLaneScheduler};
use queuekit::DrainLease;

use super::support::{in_flight, open_sqlite_estate, queue_sibling_path, signal_job, signals, NOW_EPOCH_SECS};
use crate::scratch::ScratchDir;

// ── Vector 4 ─────────────────────────────────────────────────────────────────

/// Vector 4 (K-327). A signals row claimed and never replied, with no live
/// lease held, is returned to new by the sweep, which reports one row. The
/// row then claims again.
#[test]
fn k327_sweep_stale_in_flight_returns_stale_signals_row_to_new() {
    let scratch = ScratchDir::new("k327-stale");
    let (coord, handle, _storage) = open_sqlite_estate(&scratch.file("estate.sqlite"));
    let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("signals lane must open");
    let job = signal_job("k327-stale-0001");
    lane.signals_queue().send(&job).expect("enqueue on the signals lane");
    let claimed = lane
        .signals_queue()
        .drain_for_stream(&signals(), 10, NOW_EPOCH_SECS)
        .expect("claim the signals row");
    assert_eq!(claimed.len(), 1, "the enqueued row must be claimed");
    assert_eq!(in_flight(&lane), 1, "a claimed, unreplied row is in flight before the sweep");

    assert_eq!(
        lane.sweep_stale_in_flight(NOW_EPOCH_SECS),
        1,
        "the sweep must reclaim the one stale signals row"
    );
    assert_eq!(in_flight(&lane), 0, "no signals row may stay in flight after the sweep");

    let again = lane
        .signals_queue()
        .drain_for_stream(&signals(), 10, NOW_EPOCH_SECS)
        .expect("re-claim after the sweep");
    assert_eq!(again.len(), 1, "the reclaimed row must be claimable again");
    assert_eq!(again[0].0.id.0, job.id.0, "the same signal job must come back");
}

// ── Vector 5 ─────────────────────────────────────────────────────────────────

/// Vector 5 (K-327). The same kind of claimed row stays in flight while a
/// different live owner holds the "signals" lease in the queue's directory.
/// The probe defends the live drainer, so the sweep reclaims nothing.
#[test]
fn k327_sweep_stale_in_flight_leaves_row_when_lease_held_by_live_owner() {
    let scratch = ScratchDir::new("k327-held");
    let (coord, handle, storage) = open_sqlite_estate(&scratch.file("estate.sqlite"));
    let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("signals lane must open");
    let job = signal_job("k327-held-0001");
    lane.signals_queue().send(&job).expect("enqueue on the signals lane");
    let claimed = lane
        .signals_queue()
        .drain_for_stream(&signals(), 10, NOW_EPOCH_SECS)
        .expect("claim the signals row");
    assert_eq!(claimed.len(), 1, "the enqueued row must be claimed");

    let sibling = queue_sibling_path(storage.as_ref());
    let dir = sibling.parent().expect("the queue sibling sits in a directory");
    // The owner token carries this process's pid, which is live, so the
    // holder counts as alive for the probe's liveness check.
    let drainer = DrainLease::new(
        dir,
        "signals",
        format!("pid-{}-live-drainer", std::process::id()),
    );
    assert!(drainer.try_acquire(NOW_EPOCH_SECS), "the live drainer must take the signals lease");
    let observer = DrainLease::new(dir, "signals", "observer".to_string());
    assert!(
        observer.is_held_by_other(NOW_EPOCH_SECS),
        "precondition: the signals lease must read as held by another live owner"
    );

    assert_eq!(
        lane.sweep_stale_in_flight(NOW_EPOCH_SECS),
        0,
        "a live lease holder must block the reclaim"
    );
    assert_eq!(in_flight(&lane), 1, "the row must stay in flight under a live lease");

    drainer.release();
}

// ── Vector 8 ─────────────────────────────────────────────────────────────────

/// Vector 8 (K-327). Two lanes minted for the same estate in this process
/// share a drain-lease owner. Lane B's actual lease protects its in-flight row
/// from lane A's sweep, which must use the distinct GC probe, not its own lease.
#[test]
fn k327_sweep_stale_in_flight_leaves_row_when_same_estate_sibling_holds_lease() {
    let scratch = ScratchDir::new("k327-sibling-held");
    let (coord, handle, _storage) = open_sqlite_estate(&scratch.file("estate.sqlite"));
    let lane_a = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("SQLite signals lane A must open");
    let lane_b = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("SQLite signals lane B must open");
    let job = signal_job("k327-sibling-held-0001");
    lane_a.signals_queue().send(&job).expect("enqueue on the shared signals lane");

    let drainer = lane_b.drain_lease().expect("lane B must carry its actual SQLite drain lease");
    assert!(drainer.try_acquire(NOW_EPOCH_SECS), "lane B must take the signals lease");
    assert!(
        !lane_a
            .drain_lease()
            .expect("lane A must carry its actual SQLite drain lease")
            .is_held_by_other(NOW_EPOCH_SECS),
        "precondition: lane A's own lease does not distinguish its same-estate sibling's owner"
    );

    let claimed = lane_b
        .signals_queue()
        .drain_for_stream(&signals(), 10, NOW_EPOCH_SECS)
        .expect("lane B must claim the shared signals row");
    assert_eq!(claimed.len(), 1, "lane B must claim the enqueued row");
    assert_eq!(claimed[0].0.id.0, job.id.0, "lane B must claim the same signal job");
    assert_eq!(in_flight(&lane_a), 1, "lane A must see lane B's row in flight");

    assert_eq!(
        lane_a.sweep_stale_in_flight(NOW_EPOCH_SECS),
        0,
        "the GC probe must protect a same-estate sibling lane's live in-flight row"
    );
    assert_eq!(in_flight(&lane_b), 1, "lane B's row must stay in flight under its live lease");

    drainer.release();
}
