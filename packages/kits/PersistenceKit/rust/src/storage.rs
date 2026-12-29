//! The `Storage` trait, kept whole: its default methods are its body. Every other storage item lives in `storage/`; the public ones are re-exported here.

use crate::audit_log::AuditLog;
use crate::blob_store::BlobStore;
use crate::bulk_write_options::BulkWriteOptions;
use crate::dataset_store::DatasetStore;
use crate::error::{StorageError, StorageResult};
use crate::observer::StorageObserver;
use crate::row_store::RowStore;
use crate::schema::SchemaDeclaration;
use crate::wal_checkpoint_mode::WalCheckpointMode;
use crate::wal_checkpoint_result::WalCheckpointResult;
use std::sync::Arc;

mod estate_configuration_sqlite_cache;
mod sqlite_temp_store;
mod sqlite_synchronous;
mod estate_configuration_sqlite_synchronous;
mod backend_configuration;
mod backend_configuration_debug;
mod derive_queue_sibling_id;
mod estate_configuration;
mod estate_configuration_constructors;
mod estate_configuration_queue_sibling;
mod isolation_level;
mod novel_token_tagger_choice;
mod physical_memory_bytes;
mod residency_hint;
mod resident_index_budget;
mod schema_kit_rename_outcome;
mod schema_ledger_version;
pub(crate) mod schema_ladder_backend;
pub(crate) mod schema_ladder_base;
mod storage_transaction;
mod validate_table_exists_name;
mod with_transaction;

pub use backend_configuration::BackendConfiguration;
pub use estate_configuration::EstateConfiguration;
pub use isolation_level::IsolationLevel;
pub use novel_token_tagger_choice::NovelTokenTaggerChoice;
pub use physical_memory_bytes::physical_memory_bytes;
pub use residency_hint::ResidencyHint;
pub use resident_index_budget::ResidentIndexBudget;
pub use schema_kit_rename_outcome::SchemaKitRenameOutcome;
pub use schema_ledger_version::SchemaLedgerVersion;
pub use schema_ladder_base::SchemaLadderBase;
pub use sqlite_temp_store::SqliteTempStore;
pub use sqlite_synchronous::SqliteSynchronous;
pub use storage_transaction::StorageTransaction;
pub use with_transaction::with_transaction;
// The backends' `table_exists` reach it as `crate::storage::validate_table_exists_name`.
pub(crate) use validate_table_exists_name::validate_table_exists_name;

/// Storage trait. `transaction` is non-generic: the trait must stay object-safe
/// (`dyn Storage` is used throughout), so the block returns `StorageResult<()>`
/// (Ok commits, Err rolls back) and surfaces results via its own closure
/// environment.
pub trait Storage: Send + Sync {
    fn configuration(&self) -> &EstateConfiguration;
    fn row_store(&self) -> Arc<dyn RowStore>;
    fn blob_store(&self) -> Arc<dyn BlobStore>;
    fn audit_log(&self) -> Arc<dyn AuditLog>;
    fn observer(&self) -> Arc<dyn StorageObserver>;

    /// Capture one bounded, backend-consistent copy of the Locus `drawers`
    /// and `nodes` tables. This is deliberately separate from the general
    /// RowStore API because the two tables must share one read snapshot and no
    /// partial result may escape an over-limit capture.
    fn capture_inventory_snapshot(
        &self,
        limits: crate::inventory_snapshot::InventorySnapshotLimits,
    ) -> crate::inventory_snapshot::InventorySnapshotResult<
        crate::inventory_snapshot::InventorySnapshot,
    > {
        let _ = limits;
        Err(crate::inventory_snapshot::InventorySnapshotError::from(
            StorageError::FeatureGated {
                feature: "inventorySnapshot".to_owned(),
            },
        ))
    }

    /// Dataset store for user-defined tabular data.
    ///
    /// Returns `Err(StorageError::FeatureGated { feature: "datasetStore" })` by
    /// default so existing `Storage` conformers, including third-party
    /// conformers, keep compiling without modification. `SqliteStorage`,
    /// `PostgresStorage` and `InMemoryStorage` override this.
    fn dataset_store(&self) -> StorageResult<Arc<dyn DatasetStore>> {
        Err(StorageError::FeatureGated {
            feature: "datasetStore".to_string(),
        })
    }

    /// Merge a bulk-import shard database into this estate in one pass:
    /// attach the shard file at `shard_path` as `shard`, keyed with this
    /// estate's own whole-file key, run `copy_sql` in one transaction, commit,
    /// and always detach. Copy statements name the shard's tables as
    /// `shard.<table>`, e.g.
    /// `INSERT OR REPLACE INTO iix_termfreqs SELECT ... FROM shard.iix_termfreqs ORDER BY term, item_id`.
    ///
    /// The merge is a write on the estate connection, so it takes the
    /// foreign-write gate: while another thread's transaction is open it
    /// waits for that transaction to end rather than joining it
    /// (PERSISTENCEKIT_SPEC B-2a). Inside the caller's own transaction
    /// it is refused before the connection is touched: the merge opens its own
    /// `BEGIN IMMEDIATE`, which cannot nest, and SQLite accepts an ATTACH
    /// inside an open transaction but cannot DETACH the shard until that
    /// transaction ends, so the shard would stay attached and every later
    /// merge would fail.
    ///
    /// `SqliteStorage` refuses a `shard_path` that is absent or a zero-length
    /// regular file beside its `<shard_path>.pre-encryption` aside with
    /// `BackendError` carrying the R-93 guard text, before the ATTACH, and nothing
    /// is created or altered (PERSISTENCEKIT_SPEC R-93, R-123).
    ///
    /// The merge delivers no row change notifications: the copy statements run as raw SQL.
    /// A caching implementation (`SqliteStorage`) evicts its own present-read cache
    /// entries on every return, success or failure; other observers are not notified.
    ///
    /// Returns `Err(StorageError::FeatureGated { feature: "mergeShard" })` by
    /// default: only `SqliteStorage` has a file to attach. A `Storage` that
    /// wraps a SQLite estate for a consumer that merges shards must forward
    /// this to its base, or the consumer gets the `FeatureGated` default.
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        let _ = (shard_path, copy_sql);
        Err(StorageError::FeatureGated {
            feature: "mergeShard".to_string(),
        })
    }

    /// True when the estate is meant to be whole-file encrypted (something is
    /// at its install key path, or the configuration carries a FullDatabase
    /// key) but its file is still plaintext, so it was opened plaintext
    /// (ruling R-32): "encryption pending: run `mootx01 upgrade`", which
    /// encrypts it with the same key. Defaults to `false`; `SqliteStorage`
    /// overrides it, and a `Storage` that wraps another forwards it.
    fn encryption_pending(&self) -> bool {
        false
    }

    /// Open the backend (run migrations up to the declared schema version).
    /// First validate all declared SQL identifiers, then require a non-empty
    /// kit ID containing only bytes 0x21..=0x7e (`ConstraintViolation`). Both
    /// checks precede write admission, ledger access and registration.
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()>;

    /// Close the backend cleanly. Idempotent.
    fn close(&self) -> StorageResult<()>;

    /// Current schema version applied to the backend.
    fn current_schema_version(&self) -> StorageResult<i32>;

    /// Current schema version for a specific kit on this backend.
    /// Each kit migrates independently when multiple kits share one storage;
    /// this method returns the version recorded for `kit_id` alone, not the
    /// global maximum across all kits.
    ///
    /// SQLite, PostgreSQL and InMemory answer through
    /// `schema_ledger_version_for`: an absent ledger (`Absent`) is 0, a
    /// present ledger with no row for the kit is 0, `Version(n)` is n, and
    /// every error from that read (a failed probe or read, a closed
    /// PostgreSQL pool, a non-integer stored version, a ledger without a
    /// `version` column) propagates; none is reported as 0.
    fn current_schema_version_for(&self, _kit_id: &str) -> StorageResult<i32> {
        // The default answers with the global `current_schema_version`, for a
        // conformer that keeps no per-kit ledger. The in-kit backends override it.
        self.current_schema_version()
    }

    /// The schema ledger's state for `kit_id`, read from the backend.
    ///
    /// `Ok(SchemaLedgerVersion::Absent)` means exactly that the ledger base
    /// table does not exist: on SQLite no `table` named
    /// `_storagekit_migrations` (ASCII case folded) in `main.sqlite_master`; on
    /// PostgreSQL no base or partitioned table `_storagekit_meta` under the
    /// pool's search path (a view of that name is not a ledger); on InMemory no
    /// `open` or `migrate` on this instance has passed identifier validation.
    /// `open_existing` does not create the ledger. An `open` or `migrate`
    /// refused by identifier validation stops before the ledger is created and
    /// leaves it absent; one that fails after that point (a ladder hole, a
    /// non-integer stored version, a failed hop) can leave the ledger present.
    /// A transaction rollback restores the ledger the transaction started with.
    ///
    /// When the ledger exists the answer is `Version(n)`, the kit's stored
    /// version, and `Version(0)` when it holds no row for the kit; that case is
    /// never `Absent`. A stored value that is not an integer is an error
    /// (SQLite `BackendError`, PostgreSQL `CorruptStoredValue`).
    ///
    /// Only absence is `Absent`. Any other failure (a failed probe or read, a
    /// closed PostgreSQL pool, a ledger table without a `version` column) is
    /// returned as an error and never mapped to `Absent` or `Version(0)`.
    ///
    /// Read only: no DDL, no row or audit write, no write turn, no registry or
    /// cache change.
    ///
    /// Returns `Err(StorageError::FeatureGated { feature: "schemaLedgerVersion" })`
    /// by default: a `Storage` that wraps another must forward this to its
    /// base, or its callers get the `FeatureGated` default.
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        let _ = kit_id;
        Err(StorageError::FeatureGated {
            feature: "schemaLedgerVersion".to_string(),
        })
    }

    /// Whether a base table named `name` is physically present in this
    /// estate's storage, read from the backend catalog.
    ///
    /// The answer is independent of declarations and reads no registry: a
    /// declared table that is physically absent answers `false`, and a
    /// physically present table no declaration names answers `true`. A view,
    /// an index or a sequence of that name answers `false`. Nothing is written
    /// and no write turn is taken.
    ///
    /// Order of checks, identical on every backend:
    /// 1. `validate_sql_identifier(name)`: a refused name is
    ///    `InvalidIdentifier`, before any SQL or state access.
    /// 2. A name under the reserved `_storagekit_` prefix is
    ///    `InvalidQuery { detail: "reserved table name: <name>" }`: the
    ///    kit-internal tables exist on SQLite and PostgreSQL but not on
    ///    InMemory, and answering them would break cross-backend parity. The
    ///    prefix check is ASCII case-insensitive on SQLite, which folds ASCII
    ///    case on lookup, and exact on PostgreSQL and InMemory.
    /// 3. The catalog lookup, with the name bound as a parameter.
    ///
    /// Case follows each backend's read resolution: SQLite folds ASCII case
    /// (`T` finds `t`), PostgreSQL and InMemory are exact. SQLite looks in
    /// `main` only, so a transiently attached shard and temp tables are not
    /// seen. PostgreSQL resolves through the pool's pinned search path, as
    /// reads do.
    ///
    /// Only absence is `Ok(false)`. Any other failure (a failed catalog
    /// statement, a closed or unreachable PostgreSQL pool) is returned
    /// unchanged and never mapped to `false`.
    ///
    /// Returns `Err(StorageError::FeatureGated { feature: "tableExists" })` by
    /// default: a `Storage` that wraps another must forward this to its base,
    /// or its callers get the `FeatureGated` default.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        let _ = name;
        Err(StorageError::FeatureGated {
            feature: "tableExists".to_string(),
        })
    }

    /// Whether the kit-internal base table `_storagekit_audit` is present,
    /// read from the backend catalog on the storage's own connection.
    ///
    /// A view or an index of that name is not the table and answers `false`.
    /// Nothing is written: no write turn, no migration, no second connection.
    /// `table_exists` still refuses the reserved `_storagekit_` prefix; this is
    /// the one question it answers for the audit table.
    ///
    /// Per backend:
    /// - SQLite: a `type = 'table'` row of `main.sqlite_master` with the name
    ///   compared `COLLATE NOCASE`.
    /// - PostgreSQL: a `pg_class` row of `relkind` `r` or `p`, resolved through
    ///   the pool's pinned search path.
    /// - InMemory: the virtual audit table, which a non-empty audit append
    ///   materializes.
    ///
    /// Only absence is `Ok(false)`. Any other failure (a failed catalog
    /// statement, a closed or unreachable PostgreSQL pool) is returned
    /// unchanged and never mapped to `false`.
    ///
    /// Returns `Err(StorageError::FeatureGated { feature: "auditTableExists" })`
    /// by default: a `Storage` that wraps another must forward this to its
    /// base, or its callers get the `FeatureGated` default.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        Err(StorageError::FeatureGated {
            feature: "auditTableExists".to_string(),
        })
    }

    fn has_no_tables(&self) -> StorageResult<bool> {
        Err(StorageError::FeatureGated {
            feature: "hasNoTables".to_string(),
        })
    }

    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> {
        None
    }

    fn database_has_user_tables(&self) -> StorageResult<bool> {
        Err(StorageError::FeatureGated {
            feature: "databaseHasUserTables".to_string(),
        })
    }

    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        let _ = schema;
        Err(StorageError::FeatureGated {
            feature: "readOnlySchemaRegistration".to_string(),
        })
    }

    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        let _ = schema;
        Err(StorageError::FeatureGated {
            feature: "openExistingForUpgrade".to_string(),
        })
    }

    /// Move the schema-version ledger row recorded for `old_kit_id` to
    /// `new_kit_id`, keeping its version and its applied-at instant (SPEC
    /// I-7a). Both inputs must be non-empty kit IDs whose bytes are all in
    /// 0x21..=0x7e. An invalid input returns `ConstraintViolation` before write
    /// admission, pool checkout, transaction creation or ledger access, even
    /// when both IDs are equal or no row exists. No normalization or trimming
    /// occurs; punctuation in that range is valid.
    ///
    /// A kit's ledger row is keyed by its `kit_id`. When a kit changes its id
    /// the row must move with it, or `open` under the new id reads version 0
    /// and replays the kit's ladder from the start on a populated estate. The
    /// operation never creates a version and never runs a migration step:
    /// `Renamed { version }` when a row under `old_kit_id` moved; `NoRow` when
    /// no row exists under `old_kit_id` (nothing changed); `Conflict { .. }`
    /// when rows exist under both ids (nothing changed; the caller decides).
    /// Registered table-declaration ownership follows a successful ledger move
    /// immediately, including inside a transaction, and returns to the source
    /// kit if that transaction level rolls back. NoRow, Conflict and a failed
    /// ledger update leave ownership unchanged.
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome>;

    /// Apply migrations forward to the schema's declared version.
    /// Validate all SQL identifiers, then the kit ID as `open` does, before
    /// write admission, ledger access or registration.
    /// Forward-only, fail-fast per Q4. On SQLite a rolled-back transaction
    /// restores the table declarations this migrate registered, replaced or
    /// pruned (SPEC transaction rule, S-50). A `migrate` that is refused, or
    /// that fails before any of its hops commits, leaves the table declarations
    /// and kit ownership it found, outside a transaction and when the owner
    /// catches the failure and then commits (SPEC I-7a, S-59). With pending
    /// hops, newly declared tables belong to the first hop and roll back with
    /// it (S-88). After each committed hop, all backends keep that hop's
    /// resulting declarations, so a later failure preserves the committed
    /// layout (S-89). SQLite and PostgreSQL seed unregistered tables inside the
    /// first hop, after table creation, from declared columns physically present;
    /// registered tables seed from the registry. They register the full declaration
    /// after the ladder and DDL succeed. InMemory refuses a ladder hole before
    /// changing state and restores a failed hop's entry state.
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()>;

    /// Run `block` inside a transaction. The block receives a
    /// `StorageTransaction` whose stores participate in the transaction;
    /// returning `Ok(())` commits, returning `Err` rolls back and propagates
    /// the error. Object-safe (no generic return): the block captures any
    /// results through its own environment.
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()>;

    /// Run `block` as one bulk-write pass: the automatic WAL checkpoint is
    /// raised to a bounded log size for its duration, and the log is
    /// checkpointed with TRUNCATE (back to zero bytes) when the pass ends
    /// (success or failure). A panic unwinding out of `block` also closes the
    /// bracket (depth and threshold restored, checkpoint run) and propagates.
    ///
    /// SQLite checkpoints (and fsyncs) inside whichever commit pushes the WAL
    /// past its auto-checkpoint threshold, so at the default 1000 pages a pass
    /// that commits many large transactions pays a checkpoint per commit.
    /// Inside this bracket the threshold is the enclosing deferred bracket's
    /// (`with_deferred_checkpoints`), else `sqlite::BULK_WRITE_WAL_PAGES`
    /// (about 128 MB): one checkpoint folds many commits, the next write
    /// restarts the log, and the WAL file never holds more than the bound plus
    /// one transaction however long the pass runs. Committed transactions are
    /// exactly as durable as before, unless the caller opts out
    /// (`with_bulk_writes_options`). Brackets nest; only the outermost sets
    /// and restores the threshold. Backends with no write-ahead log run
    /// `block` unchanged (the default), and a wrapping backend must forward to
    /// the one it wraps.
    fn with_bulk_writes(
        &self,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        block()
    }

    /// Run `block` as one bulk-write pass (`with_bulk_writes`) with `options`.
    /// `BulkWriteOptions::DURABLE` is exactly `with_bulk_writes`.
    ///
    /// `BulkWriteOptions::RELAXED_DURABILITY` (off by default) lets SQLite run
    /// the span with `PRAGMA synchronous = OFF`: the outermost bracket reads
    /// and saves its connection's level, sets OFF, and its close restores the
    /// saved level first, then the threshold and the checkpoint, on `Ok`, on
    /// `Err` and on a panic unwinding out of `block`. Only the outermost
    /// bracket's options count: an opted-in outermost keeps OFF across every
    /// bracket nested in it, and an opt-in nested in a durable bracket is
    /// ignored. The opted-in entry waits, as a write does, for another
    /// thread's open transaction to end; inside the caller's own transaction
    /// it fails with `BackendError` (SQLite refuses to change the level in a
    /// transaction) and `block` does not run. A failed opted-in entry leaves
    /// depth and the threshold as they were and restores `synchronous`.
    ///
    /// No write outside an open opted-in bracket ever runs at OFF. A restore
    /// that fails, at entry or at close, stays pending: every later write,
    /// transaction and bracket entry first retries it and, while it keeps
    /// failing, is refused with `BackendError` naming the pending synchronous
    /// restore, before anything is written. A close whose restore fails
    /// skips its TRUNCATE checkpoint (the threshold is still restored) and
    /// returns `BackendError` naming the restore, with `block`'s error
    /// appended when `block` failed too; when the restore succeeds, `block`'s
    /// error is returned unchanged. `close` retries a pending restore once.
    /// While a restore is pending, SQLite's checkpoint on close is off, so
    /// closing or dropping the storage runs no checkpoint at OFF. A panic unwinding out of `block` leaves a
    /// failed restore pending for the next write's retry. A restore never
    /// becomes pending inside a transaction: the opted-in entry is refused in
    /// the caller's own, the close waits out other threads', and `block`'s end
    /// before it returns.
    ///
    /// The risk: an OS crash or power loss during the span can lose
    /// transactions committed in it, and SQLite does not promise the file
    /// survives intact; an application crash alone loses nothing committed.
    ///
    /// Backends that do not override this (every non-SQLite backend) ignore
    /// the options and run `with_bulk_writes` (the default): the opt-in is a
    /// permission to relax, never a requirement.
    fn with_bulk_writes_options(
        &self,
        _options: BulkWriteOptions,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.with_bulk_writes(block)
    }

    /// Run `block` with the named secondary indices dropped, and recreate them
    /// when it ends (success or failure), so a bulk load does not maintain them
    /// row by row.
    ///
    /// Every name is checked first, in the order given, before anything is
    /// dropped: a name no schema registered on this storage declares, or a
    /// UNIQUE index (dropping it would let duplicates in), fails with
    /// `InvalidQuery` naming the first such name, and `block` does not run.
    /// Duplicate names count once; an empty list runs `block`. An admitted
    /// storage that is not activated refuses before any check. Windows nest
    /// with each other and with the checkpoint brackets: a name stays dropped
    /// until the last open window naming it closes, and only the names this
    /// window named are recreated, from their declarations.
    ///
    /// A failed drop recreates the names already dropped and fails with
    /// `BackendError` without running `block`. When every recreate succeeds
    /// the result is `block`'s, unchanged. A failed recreate fails the call
    /// with `BackendError` naming the first failing index, with `block`'s own
    /// error appended when it failed too; a recreate failure is never dropped.
    /// A panic unwinding out of `block` also closes the window as a failure
    /// does (counts lowered, the last window's names recreated, every name
    /// attempted) and propagates.
    /// After a crash inside the window the index stays absent until the next
    /// activated writer `open` or `migrate` of a schema declaring it recreates
    /// it; `open_existing` and admission do not. Backends whose indices cost
    /// nothing to keep, or that should not take DDL locks, run `block`
    /// unchanged (the default), and a wrapping backend must forward to the one
    /// it wraps.
    fn with_indices_dropped(
        &self,
        names: &[&str],
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        let _ = names;
        block()
    }

    /// Run `block` with WAL checkpoints deferred to a bounded log size: the
    /// automatic checkpoint fires only once the WAL holds `wal_pages` pages, not
    /// at SQLite's default 1000.
    ///
    /// For a long run of steady writes (a drain's duty batches) whose commits each
    /// dirty hundreds of scattered pages of a large database: at the default
    /// threshold nearly every commit pays a checkpoint that copies its pages into
    /// the main file and fsyncs it; deferred, one checkpoint folds many commits,
    /// and a page rewritten by several of them is copied once. The WAL stays
    /// bounded, other connections keep reading throughout, and committed
    /// transactions are exactly as durable as before. Brackets nest; the outermost
    /// sets and restores the threshold however `block` ends, a panic included;
    /// a bulk-write bracket opened inside one takes
    /// this bound, and one already open keeps its own until it closes. Backends
    /// with no write-ahead log run `block` unchanged (the default), and a wrapping
    /// backend must forward to the one it wraps.
    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        let _ = wal_pages;
        block()
    }

    /// Run one WAL checkpoint now, so a caller can checkpoint off its writer
    /// thread instead of leaving it to the automatic one a commit triggers.
    /// The result is SQLite's `PRAGMA wal_checkpoint(<mode>)` row as returned.
    /// `Passive` never waits; `Truncate` waits up to the busy timeout for
    /// readers and the writer, and when it gets through (`busy` false) it has
    /// checkpointed every frame and truncated the `-wal` file to 0 bytes
    /// (`WalCheckpointMode`).
    ///
    /// Inside an open deferred-checkpoint or bulk-write bracket it runs
    /// without changing either bracket's depth or threshold, and it neither
    /// opens nor closes one. An admitted storage that is not activated
    /// refuses with `BackendError`, as does a storage with a transaction open
    /// on it. Backends with no write-ahead log answer
    /// `WalCheckpointResult::NO_WAL` (the default), and a wrapping backend
    /// must forward to the one it wraps.
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        let _ = mode;
        Ok(WalCheckpointResult::NO_WAL)
    }

    /// Estimate of the filesystem bytes `perform_maintenance` would release
    /// SQLite: freelist pages × page size + WAL
    /// file bytes. Default (and the explicit contract for backends with no
    /// client-reclaimable pages): 0.
    ///
    /// Lives on `Storage` (defaulted) rather than a separate trait because
    /// `dyn Storage` cannot be capability-probed at runtime.
    fn estimated_reclaimable_bytes(
        &self,
    ) -> Result<i64, crate::maintenance::MaintenanceError> {
        Ok(0)
    }

    /// Run the physical maintenance pass (SQLite: WAL checkpoint + VACUUM)
    /// with the contract declared in `crate::maintenance`: quiescence check,
    /// disk-capacity preflight, per-phase progress, phase-boundary
    /// cancellation, and post-operation introspection. The default is the
    /// explicit "not implemented" no-op report; SQLite overrides with the
    /// real operation, in-memory and PostgreSQL override with their
    /// documented no-op reports.
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(crate::maintenance::MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<crate::maintenance::MaintenanceReport, crate::maintenance::MaintenanceError>
    {
        let _ = (progress, should_cancel);
        Ok(crate::maintenance::MaintenanceReport::no_op(
            "unsupported",
            "backend does not implement physical maintenance",
        ))
    }
}
