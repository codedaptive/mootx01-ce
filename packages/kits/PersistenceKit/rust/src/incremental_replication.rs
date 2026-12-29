//! Incremental replication dirty-set (§6).
//!
//! Replication session: `IncrementalReplicationSession`.
//!
//! DESIGN CHOICE — watermark + re-scan (not a durable dirty table):
//!
//!   Two approaches exist:
//!   A) Durable dirty table: write (table, pk) to a separate table on each observer
//!      event; drain on sync; delete drained rows.
//!   B) In-memory accumulation + watermark: accumulate (table, pkValues) in a
//!      Mutex-guarded set while the session is alive; re-scan dirty rows from the
//!      source on sync; persist only the HLC watermark in the cursor.
//!
//!   We chose (B) for three reasons:
//!   1. The cursor already carries an HLC watermark; extending it to own the
//!      dirty-set is a natural fit and requires no new schema.
//!   2. A durable dirty table would bind this module to a specific backend schema,
//!      violating the module's backend-agnostic design.
//!   3. Re-read on sync is O(dirty count) — cheap.
//!
//!   TWO GRANULARITIES OF DIRT — why (B) alone is not enough:
//!
//!   Approach (B) can only name a row when the observer event carries that
//!   row's primary-key values. The durable backends do not always supply them:
//!   Deletes carry no values; an update can also withhold an undecodable row.
//!   Even a full post-update row cannot identify the former primary key when
//!   that key changed or the changed columns are unknown. Nothing else in the
//!   change recovers that former identity —
//!   `TableChange.hlc` is `None` at every emission site, no schema-wide
//!   modified-at column exists, and `row_key` is a one-way UUID: the first
//!   primary-key column's UUID, a hash of the key value(s) (a single TEXT key,
//!   a single key declared Int, or every column of a composite key), or a
//!   fresh mint, so it cannot be inverted back into the primary-key values.
//!
//!   So the session tracks dirt at two granularities:
//!     ROW dirt   — the change carried its primary-key values. Re-scan exactly
//!                  that row; absent in the source means "delete at the
//!                  destination", present means "upsert".
//!     TABLE dirt — the change did not. The row cannot be named, but the TABLE
//!                  can, so the whole table is re-scanned and reconciled: every
//!                  source row is upserted, and every destination row whose
//!                  primary key is absent from the source is deleted. The
//!                  deletion half is what carries an expunge, a tombstone, or
//!                  an erasure across; without it a value-less delete would
//!                  vanish. It is the row-level form of the rule the
//!                  full-snapshot path already applies to blobs: a replica that holds
//!                  keys the source does not is divergence.
//!
//!   A change the session cannot resolve at EITHER granularity — a table that
//!   declares no primary key, so there is no column set to reconcile on — does
//!   not vanish either. It marks the cycle INCOMPLETE (see the watermark
//!   contract below). An observed change always produces propagation or a
//!   surfaced refusal; it is never silently dropped.
//!
//!   MIRROR ASSUMPTION: table-granularity dirt reconciles the destination
//!   against the source, so this module's declared model — destination mirrors
//!   source — is load-bearing. A destination fanned in from several sources
//!   would lose the other sources' rows. That model is already assumed by the
//!   restart semantics below and by the blob reconciliation in the snapshot
//!   path.
//!
//!   RESTART SEMANTICS: the dirty-set is in-memory. On process restart, the
//!   caller falls back to a full snapshot. Correct: full snapshot is always a
//!   valid substitute.
//!
//! WATERMARK CONTRACT:
//!   The audit watermark advances only for a cycle that resolved every change
//!   it observed. A cycle carrying an unresolvable change copies no audit
//!   events and returns the incoming watermark unchanged, so the next cycle
//!   re-reads the same audit range. Advancing the watermark past work that was
//!   not done is what would make a missed row permanent: the destination would
//!   record that it had replicated a deletion it never received, and only a
//!   forced full snapshot could repair it.
//!
//! FAIL-LOUD CONTRACT:
//!   A StorageError encountered during a dirty-row read aborts the entire sync
//!   run immediately with the error surfaced. No partial destination state is
//!   committed — the destination transaction rolls back. Skipping corrupt rows
//!   would silently poison the destination. See §15 fail-loud read-back.
//!
//! RUST NOTES:
//!   The observer channel is `std::sync::mpsc::Receiver<TableChange>`. The
//!   session drains it via `try_recv` in a non-blocking loop before each sync
//!   run, accumulating all pending changes into the dirty-set.
//!
//!   SURFACING AN INCOMPLETE CYCLE: this crate has no logging framework — its
//!   only observability seam is Intellectus `report!`, a metrics sampler gated
//!   on `is_enabled()`, and a counter nobody consumes is not evidence. So on
//!   this port the returned `IncrementalSyncOutcome` IS the surface: it names
//!   the unresolved tables, and the held-back watermark inside it makes the
//!   refusal impossible to lose even for a caller that reads only the cursor.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod blob_dirty_accumulator;
mod dirty_drain;
mod dirty_key;
mod dirty_set;
mod extract_pk_values;
mod incremental_payload;
mod incremental_replication_session;
mod incremental_sync_outcome;
mod pk_predicate;
mod row_op;
mod table_rescan;

pub use blob_dirty_accumulator::BlobDirtyAccumulator;
pub use dirty_drain::DirtyDrain;
pub use dirty_key::DirtyKey;
pub use dirty_set::DirtySet;
pub use incremental_replication_session::IncrementalReplicationSession;
pub use incremental_sync_outcome::IncrementalSyncOutcome;

// MARK: - Tests

#[cfg(test)]
mod incremental_replication_tests;

/// Test helpers for this module's tests (`incremental_replication_tests`).
/// Declared `pub(crate)`, but only this module's tests use it: the replication
/// module's tests keep their own `make_audit_event` in
/// `replication/replication_tests/support.rs`.
#[cfg(test)]
pub(crate) mod tests_helpers;
