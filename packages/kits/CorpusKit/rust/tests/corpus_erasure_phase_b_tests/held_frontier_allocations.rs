// codechi:test rit
use super::*;

// ── Held frontier: live allocation and expunge clock floors, then transaction admission ──

/// S-249 and S-251 frontier clock: a held frontier F, recorded through the public erasure store,
/// raises the live chunk clock on every write route. The identical text of the covered source,
/// re-added at an instant below F, takes a stamp above F and the frontier-qualified identity.
/// Each route runs on its own device; the violations of all six are reported together. The
/// import-queue route waits on a public insert subscription, not on a queue barrier.
#[test]
fn held_frontier_raises_live_allocations() {
    let _guard = shared_lock();
    let frontier = HLC::new(T_EXPUNGE, 0, 1);
    let violations = collect_routes(vec![
        direct_readd_violations(frontier),
        batch_readd_violations(frontier),
        serial_readd_violations(frontier),
        sharded_readd_violations(frontier),
        queue_readd_violations(frontier),
        import_queue_readd_violations(frontier),
    ]);
    assert!(violations.is_empty(), "every route stamps above the held frontier:\n{}", violations.join("\n"));
}
