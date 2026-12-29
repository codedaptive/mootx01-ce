// SQLite savepoint nesting and transaction isolation across threads.
//
// Same-thread nesting: a `transaction()` block opened inside another nests as
// a SAVEPOINT (`Inner::nest_begin`/`nest_commit`/`nest_rollback`, driven by
// `Inner::tx_depth` and per-depth `SAVEPOINT tx_{depth}` names). An inner
// rollback undoes only the inner scope, an inner release does not commit the
// outer scope, and an outer rollback undoes everything inside it.
//
// Cross-thread isolation: every test pairs one thread ("A") driving a nesting
// pattern with a second thread ("B") that runs its own, logically independent
// `transaction()` block while A's bracket is open. `TxCoordinator` makes B
// wait until A's bracket depth returns to zero, so B's transaction is never
// absorbed as a SAVEPOINT into A's and discarded by A's rollback. Two
// assertions place B's opening: its sequence number comes after A's last
// in-callback step, and, where A commits, the boundary is proved from data:
// as the first step of B's block, a separate read-only connection on the
// estate file (WAL mode, so it sees only committed rows and never waits on
// A's write lock) must already see A's last row. That read proves A had
// committed by the time of the read, not at B's exact entry: a gate that let B
// in before A's COMMIT finished fails it unless A's COMMIT lands between B's
// entry and the read (`run_independent_bracket` states the gap). Where A
// rolls back, committed data cannot tell "rolled back" from "not yet
// committed"; that test relies on B's row surviving A's rollback instead.
//
// Also covered: two levels of nesting, inner failure with outer success, outer failure
// discarding a successful inner scope, and sequential sibling inner scopes, each crossed
// with the concurrent-thread check. These tests require `test-support` to
// observe B waiting at the gate before A closes its bracket.

#![cfg(feature = "test-support")]

mod support;

mod inner_failure;
mod nesting_matrix;
