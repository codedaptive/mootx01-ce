//! The connection state behind the lock: `Inner`.

use super::*;

pub(crate) struct Inner {
    pub(super) conn: Connection,
    pub(super) schema: Option<SchemaDeclaration>,
    /// Owning kit per table: the first registering kit owns the declaration,
    /// independently of the accumulated schema's primary kit. Schema-kit renames
    /// move owners with the ledger row; registration adds owners and
    /// `apply_schema` clears dropped tables. The shared declaration undo log
    /// restores layouts and owners together when their level rolls back.
    pub(super) table_kit_ids: BTreeMap<String, String>,
    /// One identity per registered table. Undo snapshots clone the handles;
    /// accepted registrations replace them, while ownership renames retain them.
    pub(super) table_registration_ids: BTreeMap<String, Arc<TableRegistrationIdentity>>,
    /// Per-connection transaction nesting depth.
    ///
    /// Depth 0 means no active transaction. Depth 1 means inside a `BEGIN
    /// IMMEDIATE` bracket. Depth 2+ means inside nested SAVEPOINTs
    /// (`SAVEPOINT tx_1`, `SAVEPOINT tx_2`, …) opened on top of the outer
    /// `BEGIN IMMEDIATE`. Each SAVEPOINT name is `tx_{depth_at_open}`.
    ///
    /// This counter alone only tracks HOW DEEP a bracket is nested, not
    /// WHICH thread opened it — every mutation of it must be paired with a
    /// `TxCoordinator` acquire/release so a concurrent caller on a
    /// different thread cannot have its own independent bracket silently
    /// merged into this one via the shared connection. See
    /// `TxCoordinator` for the ownership half of this invariant; do not
    /// mutate `tx_depth` from `SqliteStorage::transaction` or
    /// `SqliteDatasetStoreShim::append_rows` without going through the
    /// matching `tx_coord.acquire()` / `tx_coord.release_if_closed()` pair.
    ///
    /// One exception: `in_one_level` (migration hops and ladder replay)
    /// moves it with no acquire, because its callers hold a `WriteTurn` and
    /// the `inner` lock across the whole level, which returns `tx_depth` to
    /// its starting value before the lock is released. Do not copy that
    /// bypass without both conditions.
    pub(super) tx_depth: usize,
    /// Row and blob notifications written inside the open transaction, in
    /// write order. Delivered after the outer COMMIT succeeds; discarded by
    /// rollback, so observers never react to a write that is later rolled back.
    pub(super) pending_changes: Vec<PendingNotification>,
    /// `pending_changes.len()` when each open level began, outermost first:
    /// a nested level's rollback truncates the buffer back to its mark, its
    /// release keeps the entries for the enclosing level.
    pub(super) change_marks: Vec<usize>,
    /// Successful schema applications and ledger renames update declarations
    /// and owners. Their shared undo entries stay in write order
    /// through inner RELEASEs, are consumed in reverse on rollback, and are
    /// discarded after the outer COMMIT. This order restores a migrated layout
    /// under its current owner before unwinding an earlier ownership rename.
    pub(super) table_declaration_undos: Vec<TableDeclarationUndo>,
    /// `table_declaration_undos.len()` at each open level, outermost first;
    /// rollback undoes only the entries from that level's mark onward.
    pub(super) table_declaration_undo_marks: Vec<usize>,
    /// Where committed and out-of-transaction changes are delivered.
    pub(super) observers: Arc<ObserverRegistry>,
    /// Set when a nested level's `ROLLBACK TO SAVEPOINT` failed, so that
    /// level's rows may still be in the open transaction while its changes
    /// were already dropped. The outer COMMIT then refuses and rolls the whole
    /// transaction back instead of putting those rows on disk unannounced.
    pub(super) poisoned: bool,
    /// Set when the open transaction ended underneath its block
    /// (PERSISTENCEKIT_SPEC B-2c): a write failed and the connection was then
    /// in autocommit mode while `tx_depth > 0`. SQLite rolls the whole
    /// transaction back by itself after a full disk, an I/O error or an
    /// out-of-memory error. From then until the outermost level closes every
    /// write and the COMMIT fail with `TransactionEnded`, so nothing the block
    /// does after the error is committed on its own. Cleared when depth
    /// returns to 0.
    pub(super) ended: bool,
    /// Test-only write-count disk-full seam (PERSISTENCEKIT_SPEC B-2c). When
    /// `Some(n)`, the n-th write from now (1 = the next) does not run:
    /// `run_write` rolls back any open transaction and fails the write with
    /// SQLite's full-disk error, which is what SQLite itself does when a
    /// statement hits a full disk. Armed only through
    /// `SqliteStorage::inject_disk_full`, which exists only under `cfg(test)`
    /// or the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) disk_full_at_write: Option<usize>,
    /// Test-only pre-read disk-full seam (PERSISTENCEKIT_SPEC B-2c): when set, the next
    /// pre-read of an upsert with conflict columns or of an observed update fails as a
    /// full disk does, and the flag clears. Armed only through
    /// `SqliteStorage::inject_disk_full_at_next_pre_read` (`cfg(test)` or `test-support` only).
    #[cfg(any(test, feature = "test-support"))]
    pub(super) disk_full_at_pre_read: bool,
    /// Test-only fault seam. When set, the next `table_exists`,
    /// `audit_table_exists`, `has_no_tables` or `schema_ledger_version_for`
    /// (and so `current_schema_version_for`) catalog probe fails with `BackendError` and the flag clears, so exactly
    /// one read fails. Armed only through
    /// `SqliteStorage::fail_next_catalog_read_for_test`, which exists only
    /// under `cfg(test)` or the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fail_next_catalog_read: bool,
    /// Test-only fault seam (PERSISTENCEKIT_SPEC B-36). When set, the next
    /// index-drop window statement (its DROP or CREATE INDEX) does not run: the
    /// step runs `ROLLBACK; DROP TABLE "injected_window_statement_failure"`
    /// instead, as the Swift seam does, so an open transaction ends and the
    /// statement fails with SQLite's own "no such table" message, after the
    /// write checks. With no transaction open, ROLLBACK fails first ("cannot
    /// rollback - no transaction is active").
    /// Armed only through `SqliteStorage::fail_next_window_statement`, which
    /// exists only under `cfg(test)` or the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fail_next_window_statement: bool,
    /// Open bulk-write brackets (`Storage::with_bulk_writes`,
    /// `Storage::with_bulk_writes_options`); they nest. The checkpoint policy
    /// and `synchronous` change only on the 0 -> 1 and 1 -> 0 edges.
    pub(super) bulk_depth: usize,
    /// The `synchronous` level an opted-in outermost bulk-write bracket saved
    /// when it set it OFF; a successful restore clears it. A failed restore
    /// leaves it set: pending, once no opted-in bracket is open, and the next
    /// admission check (`require_activated`) retries it. `None` once restored.
    pub(super) bulk_synchronous_prior: Option<i64>,
    /// An opted-in outermost bulk-write bracket is open: set with the saved
    /// level at its entry, cleared on its entry's failure and at its close
    /// before the restore. While set, nothing retries the restore, so the
    /// bracket's writes and nested brackets run at OFF.
    pub(super) relaxed_bracket_open: bool,
    /// Test seam: the next this-many synchronous restores (close, entry rollback or retry) fail
    /// before their PRAGMA. Armed only through
    /// `SqliteStorage::fail_next_synchronous_restores`.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fail_next_synchronous_restores: usize,
    /// Checkpoints run by closing an outermost bulk-write bracket. Test seam:
    /// a bulk pass must perform exactly one.
    pub(super) bulk_checkpoints: usize,
    /// Outermost transactions committed on this connection. Test seam: a bulk
    /// pass over N records must commit O(N / chunk) times, not O(N).
    pub(super) commits: usize,
    /// Open deferred-checkpoint brackets (`Storage::with_deferred_checkpoints`);
    /// they nest. `deferred_pages` is the threshold the outermost one set.
    pub(super) deferred_depth: usize,
    pub(super) deferred_pages: i64,
    /// Open index-drop windows (`Storage::with_indices_dropped`) per index
    /// name; a name is absent at 0. The index is dropped on the 0 -> 1 edge and
    /// recreated on the 1 -> 0 edge, so nested windows keep it dropped.
    pub(super) indices_dropped: BTreeMap<String, usize>,
    /// Every index declaration an `open_existing` registration carried, by
    /// name, the first one seen kept, whether or not the schema already
    /// declared that name. That registration is never undone: rollback
    /// re-declares each of these whose name the restored schema lacks.
    pub(super) open_existing_indices: BTreeMap<String, IndexDeclaration>,
    /// How the connection was opened (PERSISTENCEKIT_SPEC B-35): ordinarily, or
    /// by the admission open and not yet (or already) activated. While it is
    /// `Admitted`, every write entry point, including no-op writes and
    /// transaction brackets, refuses through `require_activated` before SQL.
    pub(super) phase: OpenPhase,
    pub(super) read_snapshot_owner: Option<std::thread::ThreadId>,
    pub(super) skip_summary_sink: Option<crate::skip_summary_sink::SkipSummarySink>,
}
