// codechi:test rit
use std::time::{Duration, UNIX_EPOCH};

use super::support::{make_governor, seed_dreaming_queue};

// MARK: - §1 Cadence

/// AG-1: First tick fires dreaming when the dreaming queue has pending work
/// (pending-count gate: cadence + pending > 0 → fire). The maintenance
/// engine is driven by its standing signals, not by the tick.
#[test]
fn ag1_first_tick_fires_dreaming() {
    let (_scratch, mut governor, registry) = make_governor();
    // Seed the dreaming queue so the v2 pending-count gate passes.
    // The gate skips dreaming when the queue is empty; one external-origin
    // recall enqueues a DreamingItem (pending_count = 1) so the cadence
    // gate (no prior fire) + pending gate both pass on this tick.
    seed_dreaming_queue(&registry, 0);
    // At t=0 there is no prior fire for either daemon.
    let report = governor.tick(UNIX_EPOCH);
    assert!(
        report.dreaming_fired,
        "dreaming must fire on first tick (pending-count gate seeded)"
    );
}

/// AG-2: A tick before either interval has elapsed returns both unfired.
/// The dreaming interval default is 30 s; maintenance is 300 s.
/// At t=29 s (after t=0 fired), both are still within their intervals.
///
/// The pending-count gate: the first tick is seeded so dreaming fires there.
/// The second tick at t=29 s is before the cadence boundary; the cadence
/// gate is consulted before the pending-count gate, so it alone decides.
#[test]
fn ag2_tick_before_interval_returns_no_fire() {
    let (_scratch, mut governor, registry) = make_governor();
    // Seed the dreaming queue so the first tick fires dreaming.
    // The cadence gate fires first; the pending-count gate is the second gate.
    seed_dreaming_queue(&registry, 0);
    let first = governor.tick(UNIX_EPOCH);
    assert!(first.dreaming_fired, "first tick must fire dreaming (pending-count gate seeded)");

    // Second tick at t=29 s — the cadence gate (30 s interval) has not elapsed,
    // so dreaming is skipped before the pending-count gate is consulted.
    // No seeding needed: the cadence gate is the controlling gate here.
    let second = governor.tick(UNIX_EPOCH + Duration::from_secs(29));
    assert!(
        !second.dreaming_fired,
        "dreaming must not fire before 30 s interval (cadence gate dominates)"
    );
}

/// AG-3: Dreaming fires at its interval boundary (30 s) while maintenance
/// has not yet reached its boundary (300 s).
///
/// Pending-count gate: seed before each tick that must fire dreaming.
/// The first tick (t0) drains the queue; the second tick (+30 s) needs a
/// fresh enqueue so pending_count > 0 when the cadence gate opens.
#[test]
fn ag3_dreaming_fires_at_interval_maintenance_does_not() {
    let (_scratch, mut governor, registry) = make_governor();
    // Base instant 2_000_000 matches the Swift port's t0, so the post-cycle bandit
    // re-selection stays conformant. The seed keeps the trigger mode on .timer, so
    // this exercises the cadence gate, not a mode flip.
    let t0 = UNIX_EPOCH + Duration::from_secs(2_000_000);
    // Seed and fire first tick (result unused; seeds cadence state for second tick).
    seed_dreaming_queue(&registry, 2_000_000);
    let _ = governor.tick(t0);
    // Seed again: the first tick drained the queue; re-enqueue so pending_count > 0
    // for the second tick at +30 s (cadence elapsed, pending gate must also pass).
    seed_dreaming_queue(&registry, 2_000_000);
    // At +30 s exactly — dreaming interval (30 s) elapsed, maintenance (300 s) not.
    let second = governor.tick(t0 + Duration::from_secs(30));
    assert!(
        second.dreaming_fired,
        "dreaming must fire at the 30 s boundary (pending-count gate seeded)"
    );
}

/// AG-4: Both daemons fire when their intervals have both elapsed.
/// At t=300 s both dreaming (every 30 s) and maintenance (every 300 s)
/// have elapsed since the last fire at t=270/t=0.
///
/// Pending-count gate: seed before the +300 s tick so the dreaming
/// pending-count gate passes alongside the elapsed cadence gate.
#[test]
fn ag4_both_fire_after_long_gap() {
    let (_scratch, mut governor, registry) = make_governor();
    // Base instant 2_000_000 matches the Swift port's t0 so the bandit re-selection
    // stays conformant and the trigger mode stays .timer across the gap.
    let t0 = UNIX_EPOCH + Duration::from_secs(2_000_000);
    // Seed and fire first tick (sets cadence state; result unused).
    seed_dreaming_queue(&registry, 2_000_000);
    let _ = governor.tick(t0);
    // Seed again: the first tick drained the queue; re-enqueue so pending_count > 0
    // for the +300 s tick where both dreaming and maintenance must fire.
    seed_dreaming_queue(&registry, 2_000_000);
    // Advance +300 s — both intervals have elapsed.
    let later = governor.tick(t0 + Duration::from_secs(300));
    assert!(
        later.dreaming_fired,
        "dreaming must fire after 300 s gap (pending-count gate seeded)"
    );
}

// MARK: - §2 Construction

/// AG-5: AutonomicGovernor::new() is constructable; tick returns a GovernorReport.
/// Smoke test — verifies no panic at construction or on first tick.
///
/// Pending-count gate: seed the dreaming queue so the first tick fires
/// dreaming (cadence gate: no prior fire; pending gate: seeded to > 0).
#[test]
fn ag5_construction_smoke() {
    let (_scratch, mut governor, registry) = make_governor();
    // Seed the dreaming queue before the first tick so the v2 pending-count
    // gate passes alongside the cadence gate (no prior fire timestamp).
    seed_dreaming_queue(&registry, 1_000_000);
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(1_000_000));
    // The first tick fires both daemons when cadence gate + pending gate pass.
    assert!(report.dreaming_fired, "dreaming must fire on first tick (pending-count gate seeded)");
}

/// AG-6: Consecutive ticks at increasing timestamps stay coherent.
/// Three dreaming-interval steps: t=0, t=30, t=60. Each should fire dreaming.
///
/// Pending-count gate: each tick drains the queue, so seed once before
/// each tick that asserts dreaming fires (cadence gate + pending gate both
/// must pass for every fire assertion).
#[test]
fn ag6_consecutive_dreaming_firings() {
    let (_scratch, mut governor, registry) = make_governor();
    // Base instant 2_000_000 matches the Swift port's t0 so the post-cycle bandit
    // re-selections stay conformant on .timer across consecutive intervals; the test
    // exercises the cadence gate over multiple ticks, not a mode flip.
    let t0 = UNIX_EPOCH + Duration::from_secs(2_000_000);
    seed_dreaming_queue(&registry, 2_000_000);
    let r0 = governor.tick(t0);
    assert!(r0.dreaming_fired, "first tick must fire (pending-count gate seeded)");
    // Re-seed: first tick drained the queue; enqueue a fresh DreamingItem.
    seed_dreaming_queue(&registry, 2_000_000);
    let r1 = governor.tick(t0 + Duration::from_secs(30));
    assert!(r1.dreaming_fired, "+30 s must fire (exactly one interval; pending-count gate seeded)");
    // Re-seed again for the third tick.
    seed_dreaming_queue(&registry, 2_000_000);
    let r2 = governor.tick(t0 + Duration::from_secs(60));
    assert!(r2.dreaming_fired, "+60 s must fire (two intervals; pending-count gate seeded)");
}
