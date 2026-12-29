// SQLiteBackend+TableRegistry.swift
//
// The backend's table registry entries and their undo-log changes.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    final class TableRegistrationIdentity {}

    /// One table's declaration applied to this storage instance; `tableDeclarations`
    /// keeps one per table name so schemas owned by multiple kits can share one estate.
    ///
    /// SQLite stores UUIDs and timestamps with TEXT affinity. The declaration
    /// registry is therefore required at read time to recover their semantic
    /// `TypedValue` cases. A single retained `SchemaDeclaration` is insufficient:
    /// opening the application schema and later migrating ConvergenceKit's side
    /// schema would otherwise leave `_ck_outbox.id` decoded as `.text`.
    package struct RegisteredTableDeclaration {
        package internal(set) var kitID: String
        package let table: TableDeclaration
        // Copies in the undo log retain this identity. Every registration gets
        // a new one, even when its layout is identical, so rollback can distinguish
        // its own write from a subsequent ungated openExisting registration.
        let identity = TableRegistrationIdentity()
    }
    enum TableRegistryChange {
        case ownershipRename(tableNames: [String], oldKitID: String, newKitID: String)
        case declaration(
            tableName: String,
            previous: RegisteredTableDeclaration?,
            written: RegisteredTableDeclaration?
        )
        /// A gated schema application declared this index name first.
        case indexDeclaration(name: String)
    }
}
