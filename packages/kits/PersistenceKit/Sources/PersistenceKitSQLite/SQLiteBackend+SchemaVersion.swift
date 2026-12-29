// SQLiteBackend+SchemaVersion.swift
//
// The backend's schema version and migrations-ledger reads.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// True when `table` already has a column named `column`.
    /// Makes `.addColumn` and `.dropColumn` idempotent (SQLite lacks
    /// ADD COLUMN IF NOT EXISTS and DROP COLUMN IF EXISTS). PRAGMA table_info
    /// returns one row per column; column index 1 is the column name.
    package func columnExists(table: String, column: String) throws -> Bool {
        let stmt = try connection.prepare("PRAGMA table_info(\(SQLQuoting.identifier(table)))")
        defer { stmt.finalize() }
        while try stmt.step() {
            if stmt.columnText(1) == column { return true }
        }
        return false
    }

    func currentSchemaVersion() throws -> Int {
        let stmt = try connection.prepare("SELECT \"version\" FROM \"_storagekit_migrations\"")
        defer { stmt.finalize() }
        var maximum: Int?
        while try stmt.step() {
            let storageClass = stmt.columnType(0)
            guard storageClass == SQLITE_INTEGER else {
                throw StorageError.backendError(underlying:
                    "_storagekit_migrations.version is not an integer: stored as \(Self.storageClassName(storageClass))")
            }
            maximum = max(maximum ?? Int.min, Int(stmt.columnInt64(0)))
        }
        return maximum ?? 0
    }

    package func currentSchemaVersion(kitID: String) throws -> Int {
        switch try schemaLedgerVersion(for: kitID) {
        case .absent: return 0
        case .version(let version): return version
        }
    }

    /// What the ledger records for `kitID`; see `Storage.schemaLedgerVersion(for:)`.
    /// `.absent` when `main` has no `_storagekit_migrations` table, otherwise the
    /// strict row read (`strictLedgerVersion`), 0 when the kit has no row. Reads
    /// the catalog and one row only: no write gate, no DDL, no registry change.
    func schemaLedgerVersion(for kitID: String) throws -> SchemaLedgerVersion {
        guard try hasMigrationsLedger() else { return .absent }
        return .version(try strictLedgerVersion(kitID: kitID) ?? 0)
    }

    func hasMigrationsLedger() throws -> Bool {
        try mainHasBaseTable("_storagekit_migrations")
    }

    /// Prefix every internal table (`_storagekit_migrations`, `_storagekit_audit`, ...)
    /// carries; `tableExists` refuses names that start with it, compared in
    /// lowercase.
    static let reservedTablePrefix = "_storagekit_"

    /// The ledger row's version for `kitID`, or nil when the kit has no row.
    /// Distinct from `currentSchemaVersion(kitID:)`, which folds "no row" and
    /// "no ledger" into 0; `renameSchemaKit` must tell "no row" apart.
    func ledgerVersion(kitID: String) throws -> Int? {
        let stmt = try connection.prepare("SELECT \"version\" FROM \"_storagekit_migrations\" WHERE \"kit_id\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(kitID), at: 1)
        if try stmt.step() { return Int(stmt.columnInt64(0)) }
        return nil
    }

    package func storageLayoutVersion() throws -> Int {
        do {
            return try strictLedgerVersion(kitID: StorageLayoutLedger.kitID, sql: """
                SELECT version FROM main._storagekit_migrations WHERE kit_id = ? AND EXISTS (
                    SELECT 1 FROM main.sqlite_master WHERE type = 'table' AND name = '_storagekit_migrations' COLLATE NOCASE)
                """) ?? 0
        } catch {
            guard try hasMigrationsLedger() else { return 0 }
            throw error
        }
    }

    package func strictLedgerVersion(
        kitID: String, sql: String = #"SELECT "version" FROM "_storagekit_migrations" WHERE "kit_id" = ?"#
    ) throws -> Int? {
        let stmt = try connection.prepare(sql)
        defer { stmt.finalize() }
        try stmt.bind(.text(kitID), at: 1)
        guard try stmt.step() else { return nil }
        let storageClass = stmt.columnType(0)
        guard storageClass == SQLITE_INTEGER else {
            throw StorageError.backendError(underlying:
                "_storagekit_migrations.version for kit \(kitID) is not an integer: stored as \(Self.storageClassName(storageClass))")
        }
        return Int(stmt.columnInt64(0))
    }

    private static func storageClassName(_ storageClass: Int32) -> String {
        switch storageClass {
        case SQLITE_TEXT: return "TEXT"
        case SQLITE_FLOAT: return "REAL"
        case SQLITE_BLOB: return "BLOB"
        case SQLITE_NULL: return "NULL"
        default: return "storage class \(storageClass)"
        }
    }
}
