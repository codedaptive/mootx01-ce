// InMemoryStateActor+SchemaLedger.swift
//
// Schema-version ledger reads, table existence, existing-schema validation and
// kit rename on the state actor.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func schemaVersion() -> Int { state.schemaVersion }

    /// Per-kit schema version, keyed by kitID. Returns 0 when the ledger is
    /// absent (no `open` or `migrate` has passed validation) or holds no entry
    /// for this kit.
    func schemaVersion(for kitID: String) -> Int {
        state.kitSchemaVersions?[kitID] ?? 0
    }

    /// What the ledger records for `kitID` (`Storage.schemaLedgerVersion(for:)`):
    /// `.absent` while `kitSchemaVersions` is nil, otherwise the kit's entry or 0.
    /// Read-only: takes no write admission and changes nothing.
    func schemaLedgerVersion(for kitID: String) -> SchemaLedgerVersion {
        guard let versions = state.kitSchemaVersions else { return .absent }
        return .version(versions[kitID] ?? 0)
    }

    /// Mark the ledger present, as the SQL backends' ledger DDL does on `open` and
    /// `migrate` once validation has passed. Idempotent: an existing map, with its
    /// entries, is kept.
    func ensureLedger() {
        if state.kitSchemaVersions == nil { state.kitSchemaVersions = [:] }
    }

    /// Prefix of the names `tableExists` refuses on every backend. InMemory holds no
    /// table under it.
    static let reservedTablePrefix = "_storagekit_"

    /// Whether `name` is a key of the table map. Read-only: takes no write
    /// admission and registers nothing.
    func hasTable(_ name: String) -> Bool {
        state.tables[name] != nil
    }

    /// Read the actual table map (datasets share it) and independent internal-table
    /// existence. Row counts cannot tell whether an emptied table still exists.
    func hasNoTables() -> Bool {
        state.kitSchemaVersions == nil && state.tables.isEmpty
            && !state.blobTableExists && !state.auditTableExists
    }

    /// The checks of `openExisting`: the ledger version for `schema.kitID` equals
    /// `schema.version`, and each declared table is held with every declared column
    /// present at the declared `ColumnType`. Extra stored columns and undeclared
    /// tables are accepted. Reads state only; a refusal and a success both leave
    /// it unchanged.
    func validateExistingSchema(_ schema: SchemaDeclaration) throws {
        try schema.requireFrozenVersion(schemaVersion(for: schema.kitID))
        for table in schema.tables {
            guard let held = state.tables[table.name]?.declaration,
                  table.columns.allSatisfy({ declared in
                      held.columns.contains { $0.name == declared.name && $0.type == declared.type }
                  })
            else {
                throw StorageError.constraintViolation(detail: "frozen schema is incomplete: \(table.name)")
            }
        }
    }

    /// Move the per-kit version entry for `oldKitID` to `newKitID` (SPEC
    /// I-7a). The global `schemaVersion` is a maximum across kits and does
    /// not change.
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async -> SchemaKitRenameOutcome {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        // An absent ledger holds no row, so it is `.noRow` and stays absent.
        guard var versions = state.kitSchemaVersions,
              let oldVersion = versions[oldKitID] else { return .noRow }
        if let newVersion = versions[newKitID] {
            return .conflict(oldVersion: oldVersion, newVersion: newVersion)
        }
        versions[newKitID] = oldVersion
        versions.removeValue(forKey: oldKitID)
        state.kitSchemaVersions = versions
        return .renamed(version: oldVersion)
    }
}
