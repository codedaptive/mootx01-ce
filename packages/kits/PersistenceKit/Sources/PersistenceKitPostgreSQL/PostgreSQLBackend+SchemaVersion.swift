// PostgreSQLBackend+SchemaVersion.swift
//
// PostgreSQLBackend schema versions, ledger and kit rename.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    func currentSchemaVersion() async throws -> Int {
        let conn = try await pool.acquire()
        defer { Task { await pool.release(conn) } }
        return try await readSchemaVersion(connection: conn)
    }

    /// Per-kit schema version, read through `schemaLedgerVersion(for:)`: 0 when
    /// `_storagekit_meta` does not exist or holds no `schema_version:<kitID>` key,
    /// the stored version otherwise. Every error propagates (a closed pool, a
    /// failed probe or read, a value that is not an integer). Postgres stores
    /// per-kit versions as rows in `_storagekit_meta` under the composite key
    /// `"schema_version:<kitID>"`; the global `"schema_version"` key serves the
    /// no-arg overload. The SQLite backend keeps the same ledger in a
    /// `_storagekit_migrations` table with a `kit_id` column.
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        switch try await schemaLedgerVersion(for: kitID) {
        case .absent: return 0
        case .version(let version): return version
        }
    }

    /// What `_storagekit_meta` records for `kitID`; see
    /// `Storage.schemaLedgerVersion(for:)`. The probe is `isBaseTable`, the
    /// relkind rule `tableExists` uses, so a view named `_storagekit_meta` is not a
    /// ledger. `.absent` when it finds no base or partitioned table; otherwise the
    /// `schema_version:<kitID>` value, 0 with no key, `corruptStoredValue` when
    /// the value is not an integer. Probe and read share one acquired connection,
    /// released on every path. Writes nothing; a closed pool throws
    /// `backendUnavailable`.
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        let conn = try await pool.acquire()
        do {
            let ledger: SchemaLedgerVersion
            if try await Self.isBaseTable("_storagekit_meta", connection: conn, logger: logger) {
                ledger = .version(try await readSchemaVersion(kitID: kitID, connection: conn))
            } else {
                ledger = .absent
            }
            await pool.release(conn)
            return ledger
        } catch {
            await pool.release(conn)
            throw error
        }
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        let conn = try await pool.acquire()
        defer { Task { await pool.release(conn) } }
        guard try await Self.isBaseTable("_storagekit_meta", connection: conn, logger: logger) else { return .noRow }
        try await conn.executeSimple("BEGIN", logger: logger)
        do {
            let outcome: SchemaKitRenameOutcome
            if let oldVersion = try await ledgerVersion(kitID: oldKitID, connection: conn) {
                if let newVersion = try await ledgerVersion(kitID: newKitID, connection: conn) {
                    outcome = .conflict(oldVersion: oldVersion, newVersion: newVersion)
                } else {
                    try await conn.executeDrained(
                        "UPDATE \"_storagekit_meta\" SET \"key\" = $1 WHERE \"key\" = $2",
                        bindings: [.text("schema_version:\(newKitID)"), .text("schema_version:\(oldKitID)")],
                        logger: logger
                    )
                    outcome = .renamed(version: oldVersion)
                }
            } else {
                outcome = .noRow
            }
            try await conn.executeSimple("COMMIT", logger: logger)
            return outcome
        } catch {
            try? await conn.executeSimple("ROLLBACK", logger: logger)
            throw error
        }
    }

    package func ledgerVersion(kitID: String, connection: PostgresConnection) async throws -> Int? {
        let rows = try await connection.executeParameterized(
            "SELECT \"value\" FROM \"_storagekit_meta\" WHERE \"key\" = $1",
            bindings: [.text("schema_version:\(kitID)")],
            logger: logger
        )
        for try await row in rows {
            let access = row.makeRandomAccess()
            let text = try? access["value"].decode(String?.self, context: .default)
            guard let s = text ?? nil, let v = Int32(s).map(Int.init) else {
                throw StorageError.corruptStoredValue(table: "_storagekit_meta", column: "value",
                                                      storedText: "schema_version:\(kitID) does not read as an integer")
            }
            return v
        }
        return nil
    }
}
