// Storage+SchemaProbes.swift
//
// Protocol defaults of the Storage schema and catalog probes.

import Foundation

public extension Storage {
    /// Default: no encryption is pending. Only a backend that opens a file
    /// whose header it reads (SQLite) can report one.
    var encryptionPending: Bool { false }

    func openExisting(schema: SchemaDeclaration) async throws {
        throw StorageError.featureGated(feature: "readOnlySchemaRegistration")
    }

    /// Default: a backend that does not override `tableExists` has no catalog
    /// lookup to offer.
    func tableExists(_ name: String) async throws -> Bool {
        throw StorageError.featureGated(feature: "tableExists")
    }

    /// Default: fail closed when a conformer cannot supply the database fact.
    func hasNoTables() async throws -> Bool {
        throw StorageError.featureGated(feature: "hasNoTables")
    }

    func databaseHasUserTables() async throws -> Bool {
        throw StorageError.featureGated(feature: "databaseHasUserTables")
    }

    /// Default: a backend that does not override `schemaLedgerVersion(for:)`
    /// has no ledger probe to offer.
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        throw StorageError.featureGated(feature: "schemaLedgerVersion")
    }
}
