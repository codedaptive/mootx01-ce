//! InMemory declared indexes: query, count, update, delete and the upsert
//! conflict lookup on an indexed non-key column reach the matching rows
//! without evaluating every row, and return exactly what the scan returns.
//!
//! Visit counts. `rows_evaluated` counts each row a predicate (or the upsert
//! conflict check) is evaluated on. A predicate the column index answers
//! evaluates its candidates only; every other shape evaluates all rows.
//!
//! Equivalence. `Or([p])` is never answered from the index, so it is the
//! scan: for each indexed shape `p`, `query(p)` equals `query(Or([p]))`
//! exactly (same rows, same order, ORDER BY ties and offset/limit included),
//! and update/delete on two identical stores agree on counts and on the
//! notification sequence.
//!
//! Fixture: `items`, 8 rows, text primary key `id`; `source_id` (declared
//! index, 4 values, 2 rows each); `a`, `b` (one composite declared index);
//! `note` (not indexed, 2 values); `n` (Int). No test waits on a clock or a
//! sleep.

mod key_shapes_and_rollback;
mod mutation_sites;
mod scan_equivalence;
mod scan_helpers;
mod schema_hops;
mod support;
mod visit_counts;
