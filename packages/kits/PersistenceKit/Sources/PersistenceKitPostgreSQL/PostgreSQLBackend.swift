// PostgreSQLBackend.swift
//
// The PostgreSQL backend actor: its state, observer delivery, the open-lock key and the audit-layout refusal.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

// MARK: - Backend actor

package actor PostgreSQLBackend {
    let pool: PostgreSQLPool
    package let logger = Logger(label: "storagekit.postgres.backend")
    package var schemaDeclaration: SchemaDeclaration?
    // Snapshot-test observation seam. It changes only after PostgreSQL has
    // yielded a full row to the strict decoder.
    var inventorySnapshotFullRowMaterializations: Int = 0
    /// Cached DatasetSchema per dataset table name.
    ///
    /// Keyed by `datasetTableName(id)` (e.g. `ds_<hex>`). Populated by
    /// `createDatasetTable` and consumed by `queryDatasetRows` and
    /// `datasetColumnStats` to decode row values with the correct column types.
    /// Actor isolation serializes reads and writes without additional locking.
    var datasetSchemas: [String: DatasetSchema] = [:]
    var skipSummarySink: LenientScanSkipSink?
    /// At-rest encryption config for this estate. `nonisolated` so the row
    /// stores can read it synchronously when applying the per-row content seam
    /// (it is immutable and `Sendable`). Mode 2 (RowEncryption) is the only
    /// mode the seam acts on; FullDatabase has no PostgreSQL analogue (the
    /// server owns the schema), and plaintext is a no-op.
    nonisolated let encryptionConfig: EstateEncryptionConfig

    nonisolated let observerRegistry: PostgreSQLObserverRegistry

    init(
        pool: PostgreSQLPool, encryptionConfig: EstateEncryptionConfig,
        observerRegistry: PostgreSQLObserverRegistry
    ) {
        self.pool = pool
        self.encryptionConfig = encryptionConfig
        self.observerRegistry = observerRegistry
    }

    /// Called only after the write statement has been fully drained successfully.
    nonisolated func record(_ change: PostgreSQLPendingChange, transaction: PostgreSQLTransactionContext?) {
        if let transaction {
            transaction.record(change)
        } else {
            observerRegistry.deliver(change)
        }
    }

    /// The advisory-lock key `open(schema:)` holds while it creates tables
    /// and runs migrations. The bytes are ASCII "mootopen". Advisory locks
    /// are scoped to the current database, so this serialises the opens of
    /// one estate and never touches another database's. The key is shared with the
    /// other port's schema application, so a Swift open and a Rust open of one
    /// database exclude each other.
    /// Pinned by `estateOpenLockKeyIsTheSharedMootopenKey`.
    ///
    /// Why a lock: every open of a database shares the one estate schema
    /// (R-10), so concurrent opens run the same DDL on the same names. That
    /// is not safe in PostgreSQL: two `CREATE TABLE IF NOT EXISTS` of one
    /// table race on the catalog (23505 on pg_type), `CREATE OR REPLACE
    /// FUNCTION` races ("tuple concurrently updated"), and two migration
    /// runners would both read the old version and apply the same hop.
    static let estateOpenLockKey: Int64 = 0x6D6F_6F74_6F70_656E
}
