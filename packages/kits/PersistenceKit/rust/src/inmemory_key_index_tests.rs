//! InMemory equality deletes: how many rows a delete evaluates, and whether its
//! result matches the full scan.
//!
//! Visit counts. `rows_evaluated` counts the rows a predicate is evaluated on;
//! here every counted evaluation is a delete's. An equality, an `In`, or a `Literal`-wrapped equality on a
//! primary-key column must evaluate its candidate rows, not every row of the table.
//!
//! Equivalence. Each case runs the delete with the indexable predicate on one
//! store and with `Or([predicate])` on an identical store. An `Or` is never
//! answered from a key, so it is the scan. The two must agree on the removed
//! count, the remaining rows and the delete notifications.
//!
//! Each test uses the smallest table that shows its point: 8 rows where a visit
//! count is measured. No test waits on a clock or a sleep.

mod rewrites_and_rollback;
mod scan_comparison;
mod scan_equivalence;
mod schema_and_errors;
mod support;
mod table_fixtures;
mod visit_counts;
