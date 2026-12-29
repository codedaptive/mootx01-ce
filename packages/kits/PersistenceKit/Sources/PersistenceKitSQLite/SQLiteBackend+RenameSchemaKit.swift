// SQLiteBackend+RenameSchemaKit.swift
//
// The backend's schema kit rename, registry undo and version stamp.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func renameSchemaKit(from oldKitID: String, to newKitID: String) throws -> SchemaKitRenameOutcome {
        guard try hasMigrationsLedger(), let oldVersion = try ledgerVersion(kitID: oldKitID) else { return .noRow }
        if let newVersion = try ledgerVersion(kitID: newKitID) {
            return .conflict(oldVersion: oldVersion, newVersion: newVersion)
        }
        let stmt = try connection.prepare("UPDATE \"_storagekit_migrations\" SET \"kit_id\" = ? WHERE \"kit_id\" = ?")
        defer { stmt.finalize() }
        try stmt.bind(.text(newKitID), at: 1)
        try stmt.bind(.text(oldKitID), at: 2)
        _ = try stmt.step()
        let movedTables = tableDeclarations.keys.filter {
            tableDeclarations[$0]?.kitID == oldKitID
        }.sorted()
        for table in movedTables {
            tableDeclarations[table]?.kitID = newKitID
        }
        if inTransaction, !movedTables.isEmpty {
            pendingTableRegistryChanges.append(.ownershipRename(
                tableNames: movedTables, oldKitID: oldKitID, newKitID: newKitID
            ))
        }
        return .renamed(version: oldVersion)
    }

    /// Restore registry changes in the rolled-back transaction or level.
    /// Reverse order restores layouts before earlier ownership moves. Owner and
    /// registration-identity checks keep undo local to entries this transaction
    /// wrote; a subsequent openExisting registration is left intact.
    func undoTableRegistryChanges(since mark: Int = 0) {
        for change in pendingTableRegistryChanges[mark...].reversed() {
            switch change {
            case .ownershipRename(let tableNames, let oldKitID, let newKitID):
                for table in tableNames where tableDeclarations[table]?.kitID == newKitID {
                    tableDeclarations[table]?.kitID = oldKitID
                }
            case .declaration(let tableName, let previous, let written):
                switch (tableDeclarations[tableName], written) {
                case (.some(let current), .some(let written))
                    where current.kitID == written.kitID && current.identity === written.identity:
                    tableDeclarations[tableName] = previous
                case (.none, .none):
                    // A dropped entry is restored only while it is still absent;
                    // an openExisting registration must survive this rollback.
                    tableDeclarations[tableName] = previous
                default:
                    break
                }
            case .indexDeclaration(let name):
                declaredIndices[name] = ungatedIndexDeclarations[name]
            }
        }
        pendingTableRegistryChanges.removeSubrange(mark...)
    }

    package func recordSchemaVersion(kitID: String, version: Int) throws {
        let stmt = try connection.prepare("""
            INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at")
            VALUES (?, ?, ?)
            ON CONFLICT("kit_id") DO UPDATE SET "version" = excluded.version, "applied_at" = excluded.applied_at
            """)
        defer { stmt.finalize() }
        try stmt.bind(.text(kitID), at: 1)
        try stmt.bind(.int(Int64(version)), at: 2)
        try stmt.bind(.text(ISO8601.string(from: Date())), at: 3)
        _ = try stmt.step()
    }
}
