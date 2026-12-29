// Storage.swift: over 150 lines because the Storage protocol's requirements are one declaration.
//
// Top-level Storage protocol. Every backend conforms.
//
// Storage is RowStore + BlobStore + AuditLog + StorageObserver. It does
// NOT own a vector-search engine: dense-embedding k-NN lives solely in
// SynapseKit (SynapseKit-owned vector search persistencekit-vector-contract-correction). What
// PersistenceKit guarantees instead is the ACCOMMODATION contract — every
// backend must support vector workloads' STORAGE needs (vector-payload row
// round-trip, bulk hydration at scale, count, delete) through the general
// RowStore / BlobStore surfaces. The accommodation guarantee is machine-
// enforced by the conformance harness's vector fixtures.

import Foundation

public protocol Storage: Sendable {
    var configuration: EstateConfiguration { get }

    /// The three sub-stores, accessible outside a transaction for
    /// auto-committed single operations. For multi-op atomicity,
    /// use `transaction(_:)`.
    var rowStore: any RowStore { get }
    var blobStore: any BlobStore { get }
    var auditLog: any AuditLog { get }
    var observer: any StorageObserver { get }

    /// Dataset store for user-defined tabular data.
    ///
    /// Throws `StorageError.featureGated(feature: "datasetStore")` by default
    /// so existing `Storage` conformers keep compiling without modification.
    ///
    /// Why throwing: a plain non-throwing `var` would require every conformer
    /// to unconditionally supply a value; the throwing-accessor shape lets the
    /// default protocol-extension implementation propagate `featureGated` so
    /// unimplemented backends fail at the call site instead of at compile time.
    var datasetStore: any DatasetStore { get throws }

    /// True when the estate is meant to be whole-file encrypted (a key is
    /// configured or present) but the file is still plaintext, so it was
    /// opened plaintext (ruling R-32): "encryption pending: run
    /// `mootx01 upgrade`", which encrypts it with the same key. Defaults to
    /// `false`; the SQLite backend overrides it. Ruling R-40.
    var encryptionPending: Bool { get }

    /// Open the backend (creates files, establishes connections,
    /// runs migrations up to the declared schema version).
    /// Validates all declared SQL identifiers first, then requires `schema.kitID`
    /// to be non-empty printable ASCII (UTF-8 bytes 0x21 through 0x7E inclusive),
    /// throwing `constraintViolation` for an invalid kit ID before backend work.
    /// Kit IDs allow punctuation; no normalization or trimming is performed.
    func open(schema: SchemaDeclaration) async throws

    func openExisting(schema: SchemaDeclaration) async throws

    func openExistingForUpgrade(schema: SchemaDeclaration) async throws

    /// Whether a base table named `name` is physically present, read from the
    /// backend's catalog. Independent of declarations: a declared table that is
    /// absent answers `false`, a present undeclared table answers `true`. It
    /// reads no registry, writes nothing and takes no write gate.
    ///
    /// Order of checks, identical on every backend:
    /// 1. `validateSQLIdentifier(name)`; an invalid name throws `invalidIdentifier`
    ///    before any SQL or state access;
    /// 2. a name starting with `_storagekit_` throws
    ///    `invalidQuery(detail: "reserved table name: <name>")`. The prefix match is
    ///    ASCII case-insensitive on SQLite, which folds ASCII case on lookup, and
    ///    exact on PostgreSQL and InMemory;
    /// 3. the catalog lookup with `name` bound as a parameter. SQLite looks in
    ///    `main` only (an attached shard and temp tables are not seen) and
    ///    matches case-insensitively; PostgreSQL resolves through the pool's
    ///    search_path, as reads do, matching case-sensitively and counting only
    ///    ordinary and partitioned tables; InMemory matches the exact table key.
    ///
    /// A view, index or sequence of that name answers `false`. Any other failure
    /// (a closed connection, a SQL error) is thrown unchanged, never mapped to
    /// `false`. The default throws `StorageError.featureGated(feature: "tableExists")`.
    func tableExists(_ name: String) async throws -> Bool

    /// Whether the kit-internal base table `_storagekit_audit` is present, read
    /// from the catalog on the storage's own connection. `tableExists(_:)` still
    /// refuses the reserved prefix; this is the one question about that table a
    /// caller may ask. A view or index of that name is not the table.
    ///
    /// Writes nothing, takes no write gate, runs no migration and opens no second
    /// connection. SQLite looks in `main.sqlite_master` only, matching the name
    /// case-insensitively (NOCASE); PostgreSQL counts ordinary and partitioned
    /// tables on the pool's search_path; InMemory answers `true` once a non-empty
    /// audit append has materialized its virtual audit table.
    ///
    /// Every durable open creates the audit table (SPEC I-7, "Before the
    /// ladder"), so on SQLite and PostgreSQL it answers `true` straight after a
    /// successful open.
    ///
    /// Only absence answers `false`. Any other failure is thrown unchanged. The
    /// default throws `StorageError.featureGated(feature: "auditTableExists")`.
    func auditTableExists() async throws -> Bool

    func hasNoTables() async throws -> Bool

    func schemaLadderBase() -> SchemaLadderBase?

    func databaseHasUserTables() async throws -> Bool

    /// Close the backend cleanly. Idempotent.
    func close() async

    /// Run `block` inside a transaction at the requested isolation
    /// level. If `block` throws, the transaction rolls back.
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T

    /// Run `body` as one bulk-write pass: the automatic WAL checkpoint is
    /// raised to a bounded log size for its duration, and the log is
    /// checkpointed with TRUNCATE (back to zero bytes) when the pass ends
    /// (success or failure).
    ///
    /// SQLite checkpoints (and fsyncs) from inside whichever commit pushes the
    /// WAL past its auto-checkpoint threshold, so at the default 1000 pages a
    /// pass that commits many large transactions pays a checkpoint per commit.
    /// A whole-estate re-embed is such a pass. Inside this bracket the
    /// threshold is the enclosing deferred bracket's
    /// (`withDeferredCheckpoints`), else `SQLiteConnection.bulkWriteWALPages`
    /// (about 128 MB): one checkpoint folds many commits, the next write
    /// restarts the log, and the WAL file never holds more than the bound plus
    /// one transaction however long the pass runs. Crash safety is unchanged
    /// unless the caller opts out (`withBulkWrites(options:_:)`): committed
    /// transactions are durable in the WAL exactly as outside the bracket.
    ///
    /// Brackets nest; only the outermost one sets and restores the threshold.
    /// Backends with no write-ahead log (InMemory, PostgreSQL) run `body`
    /// unchanged.
    func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T

    /// Run `body` as one bulk-write pass (`withBulkWrites(_:)`) with
    /// `options`, each off by default; `.durable` is `withBulkWrites(_:)`.
    /// Only the outermost open bracket's options count: an option on a
    /// bracket nested in another is ignored, and an opted-in outermost
    /// bracket's options hold across every bracket nested in it.
    ///
    /// `relaxesDurability` (SQLite only): the outermost bracket saves the
    /// write connection's `PRAGMA synchronous`, sets it OFF, and restores the
    /// saved level when it closes, before the closing checkpoint, on success
    /// and on failure. No write outside an open opted-in bracket runs at OFF:
    /// a restore that fails stays pending and the close skips its
    /// checkpoint; every later write (a transaction's start included) first
    /// retries the restore, and while the retry fails the write is refused
    /// with `backendError` naming the pending synchronous restore, and
    /// nothing is written; while it is pending SQLite's checkpoint on close
    /// is off, so closing the connection runs no checkpoint at OFF (closing
    /// the storage retries the restore once first). The risk: an OS
    /// crash or power loss during the span can lose transactions committed
    /// in it, and SQLite does not promise the file
    /// survives intact; an application crash alone loses nothing committed.
    /// The opted-in entry waits, as a plain write does, for another task's
    /// open transaction to end. Opened inside the caller's own transaction it
    /// fails with `backendError` (SQLite refuses to change the safety level
    /// in a transaction) and `body` does not run. A failed opted-in entry
    /// leaves depth and the threshold as they were and restores synchronous;
    /// a restore that fails stays pending and the next write retries it. A
    /// failed restore at the close is the call's `backendError`, with
    /// `body`'s error appended when `body` failed too; when the restore
    /// succeeds, `body`'s error is returned unchanged.
    ///
    /// Backends that do not override this (InMemory, PostgreSQL, decorators
    /// that forward only `withBulkWrites(_:)`) ignore `options` and run
    /// `withBulkWrites(_:)`.
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions,
        _ body: @Sendable () async throws -> T
    ) async throws -> T

    /// Run `body` with the named secondary indices dropped, and recreate them
    /// when it ends (success or failure): a bulk load into an indexed table
    /// then pays one index build instead of an index update per row.
    ///
    /// Every name is checked, in order, before anything is dropped: a name no
    /// schema registered on this storage declared, or a UNIQUE index, refuses
    /// the call with `invalidQuery` and `body` does not run. Duplicate names
    /// count once. Only the named indices are recreated, from their declared
    /// SQL; windows nest, and a name stays dropped until the last open window
    /// naming it closes; windows also nest with `withBulkWrites` and
    /// `withDeferredCheckpoints`. An empty list runs `body`. An admitted
    /// storage that is not activated refuses before any check. A failed drop
    /// recreates the names already dropped and fails with `backendError`
    /// without running `body`. When every recreate succeeds the result is
    /// `body`'s, its error included; a failed recreate fails the call with
    /// `backendError` (carrying `body`'s error when it failed too).
    ///
    /// A crash inside the window leaves the index absent on disk; the next
    /// activated writer open (`open`, `migrate`) of the declaring schema
    /// recreates it (`openExisting` and admission do not), and calling `open`
    /// or `migrate` inside the window does the same mid-window, so callers
    /// must not. A wrapping storage must
    /// forward this method: the default runs `body` unchanged, and only the
    /// SQLite backend overrides it (InMemory has no index DDL to run;
    /// PostgreSQL's DROP INDEX would lock a shared server).
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T

    /// Run `body` with WAL checkpoints deferred to a bounded log size: the
    /// automatic checkpoint fires only once the WAL holds `walPages` pages,
    /// not at SQLite's default 1000. For a long run of steady writes (a
    /// drain's duty batches) whose commits each dirty hundreds of scattered
    /// pages of a large database: at the default threshold nearly every
    /// commit pays a checkpoint that copies its pages into the main file and
    /// fsyncs it; deferred, one checkpoint folds many commits, and a page
    /// rewritten by several of them is copied once. The WAL stays bounded,
    /// other connections keep reading throughout (nothing waits on readers),
    /// and committed transactions are exactly as durable as before.
    ///
    /// Brackets nest; the outermost sets and restores the threshold, the
    /// default threshold returns when it closes, a bulk-write bracket
    /// (`withBulkWrites`) opened inside one takes this bound, and one already
    /// open keeps its own until it closes.
    /// Backends with no write-ahead log run `body` unchanged.
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T

    /// Run one WAL checkpoint now, in `mode`, so a caller can checkpoint off
    /// its writer task instead of paying for it inside a commit. The result
    /// is SQLite's `PRAGMA wal_checkpoint` row as returned. `.passive` never
    /// waits; `.truncate` waits up to the busy timeout for readers and the
    /// writer, and when it gets through (`busy` false) it has checkpointed
    /// every frame and truncated the `-wal` file to 0 bytes
    /// (`WalCheckpointMode`).
    ///
    /// Inside an open deferred-checkpoint (`withDeferredCheckpoints`) or
    /// bulk-write (`withBulkWrites`) bracket it runs without changing either
    /// bracket's depth or threshold, and it neither opens nor closes one.
    /// An admitted storage that is not activated refuses it with
    /// `backendError`, and so does a storage with a transaction open on it.
    /// Backends with no write-ahead log answer `WalCheckpointResult.noWAL`.
    /// A wrapping storage must forward this method: the default answers
    /// `.noWAL`, and the SQLite backend overrides it.
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult

    /// Capture immutable, bounded drawer and node rows from one backend snapshot.
    /// This is a strict storage primitive: callers perform domain decoding,
    /// authorization, filtering, and ordering after capture.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot

    /// Current schema version applied to the backend.
    /// Returns the global maximum version across all kits when multiple
    /// kits share one storage. Use `currentSchemaVersion(for:)` for
    /// per-kit precision in multi-kit deployments.
    func currentSchemaVersion() async throws -> Int

    /// Current schema version for a specific kit on this backend.
    /// Each kit migrates independently when multiple kits share one storage;
    /// this method returns the version recorded for `kitID` alone, not the
    /// global maximum across all kits.
    ///
    /// Reads what `schemaLedgerVersion(for:)` reads and folds it to a number:
    /// 0 when the ledger table is absent or holds no row for `kitID`, the row's
    /// version otherwise. Every other failure that read throws propagates here
    /// too (a failed probe or read, a closed connection or pool, a ledger missing
    /// its `version` column, a stored version that is not an integer); none of
    /// them reads as 0. The range of a stored version is the backend's: Swift
    /// SQLite reads the stored 64-bit integer, PostgreSQL a signed 32-bit one.
    func currentSchemaVersion(for kitID: String) async throws -> Int

    /// What the schema-version ledger records for `kitID`, telling a missing
    /// ledger apart from a ledger with no row for the kit.
    /// - `.absent` exactly when the ledger table does not exist;
    /// - `.version(0)` when the ledger exists and holds no row for `kitID`;
    /// - `.version(n)` when its row records `n`.
    ///
    /// Every other failure throws and is never reported as `.absent` or 0: a
    /// failed catalog probe or read, a closed connection or pool, a ledger
    /// missing its `version` column, or a stored version that is not an integer.
    /// The range of a stored version is the backend's: Swift SQLite reads the
    /// stored 64-bit integer, PostgreSQL a signed 32-bit one.
    /// The call is read only: it reads the catalog and the kit's ledger row and
    /// nothing else, and writes nothing (no DDL, no row, no audit entry).
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion

    /// Move the schema-version ledger row recorded for `oldKitID` to
    /// `newKitID`, keeping its version and its applied-at instant (SPEC I-7a).
    ///
    /// A kit's ledger row is keyed by its `kitID`. When a kit changes its id
    /// the row must move with it, or `open(schema:)` under the new id reads
    /// version 0 and replays the kit's ladder from the start on a populated
    /// estate. The operation never creates a version and never runs a
    /// migration step. Both IDs must be non-empty printable ASCII (UTF-8 bytes
    /// 0x21 through 0x7E inclusive), with punctuation allowed and no normalization
    /// or trimming. The old ID is validated first, then the new ID, before write
    /// admission, a backend connection checkout or a ledger lookup. An invalid ID
    /// throws `constraintViolation` even when the IDs are equal or no row exists.
    /// For valid IDs:
    /// - `.renamed(version:)` when a row under `oldKitID` moved;
    /// - `.noRow` when no row exists under `oldKitID` (nothing changed);
    /// - `.conflict(oldVersion:newVersion:)` when rows exist under both ids
    ///   (nothing changed; the caller decides).
    ///
    /// On SQLite, a successful ledger update also immediately moves ownership
    /// of the old id's registered table declarations to the new id, so a migrate
    /// in the same transaction sees the new owner. Rolling back that transaction
    /// undoes the ownership move. `.noRow`, `.conflict` and a failed UPDATE move
    /// no ownership. InMemory restores schema state with its whole-state snapshot.
    /// PostgreSQL's migrate does not join the owner's transaction; it publishes
    /// each committed hop's layout, then the full declaration on success.
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome

    /// Apply migrations forward to the schema's declared version.
    /// Validates all SQL identifiers first, then requires a non-empty printable
    /// ASCII kit ID (bytes 0x21 through 0x7E inclusive), as `open(schema:)` does.
    /// An invalid ID throws `constraintViolation` before backend work.
    /// Forward-only, fail-fast. A refusal or failure before any hop commits leaves
    /// the registered declarations and ownership unchanged on every backend.
    /// Each committed hop registers its resulting layout; a later failed hop
    /// leaves that layout in place. SQL backends seed unregistered tables inside
    /// the first hop after creation, restricted to physically present declared
    /// columns; registered tables seed from the registry. On SQLite, a rolled-back
    /// transaction restores declarations this migrate registered, replaced or pruned
    /// only while they
    /// still match its writes; InMemory restores its whole-state snapshot.
    /// PostgreSQL migrates outside the owner's transaction (SPEC I-7, I-7a,
    /// transaction rule, S-50/S-59/S-88/S-89).
    func migrate(to schema: SchemaDeclaration) async throws
}
