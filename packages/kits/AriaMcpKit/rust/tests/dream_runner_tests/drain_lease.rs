// codechi:test rit
//! The per-estate `"dreaming"` `DrainLease`: a second dreamer stands down while
//! the first holds a fresh lease.

use queuekit::DrainLease;
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::support::NOW;

// ─────────────────────────────────────────────────────────────────────────────
// Test 4 — Lease prevents stampede (second acquirer must stand down)
// ─────────────────────────────────────────────────────────────────────────────

/// The dream command (commands/dream.rs) acquires the per-estate `"dreaming"`
/// DrainLease before calling the dream runner's entry. When a second dreamer
/// arrives while the first lease is fresh, `DrainLease::try_acquire` must
/// return `false` — the second dreamer exits immediately without running the
/// cycle.
///
/// This test drives the REAL `DrainLease` (queuekit), not a mock. It verifies
/// the lease-based stampede-prevention predicate that commands/dream.rs uses as
/// its "should I run?" decision gate. Testing `run_one_dreaming_cycle_with_after_open` twice
/// concurrently is not practical in a single-process unit test (it opens the
/// same SQLite file twice from separate OS threads), so we test the predicate
/// — the gate that prevents the double-run — directly.
#[test]
fn dream_runner_lease_prevents_stampede() {
    let scratch = ScratchDir::new("aria_mcp_dream_lease");
    let lease_dir = scratch.path();

    // First dreamer acquires the "dreaming" lease, as commands/dream.rs does.
    let token_a = Uuid::new_v4().to_string();
    let lease_a = DrainLease::new(&lease_dir, "dreaming", token_a);
    assert!(
        lease_a.try_acquire(NOW),
        "first dreamer must successfully acquire the dreaming lease"
    );

    // Second dreamer arrives with a different instance token (the dream command
    // uses a per-process nonce). The lease is held and fresh, so it must stand down.
    let token_b = Uuid::new_v4().to_string();
    let lease_b = DrainLease::new(&lease_dir, "dreaming", token_b);
    assert!(
        !lease_b.try_acquire(NOW),
        "second dreamer must NOT acquire the lease while the first holds it (stampede prevention)"
    );
    assert!(
        lease_b.is_held_by_other(NOW),
        "second dreamer must see the lease as held by another"
    );

    // Release the first lease — now the second can acquire (lease is freed).
    lease_a.release();
    assert!(
        lease_b.try_acquire(NOW),
        "second dreamer must acquire after first releases"
    );
}
