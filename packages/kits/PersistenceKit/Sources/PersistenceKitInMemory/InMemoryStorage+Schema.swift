// InMemoryStorage+Schema.swift
//
// Schema open, validation, ledger reads and migration on InMemoryStorage.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStorage {
    public func open(schema: SchemaDeclaration) async throws {
        let caching = rowStore as? CachingRowStore
        do {
            try schema.validateTableNames()
            try await stateActor.openSchema(schema)
            await caching?.invalidateAllPresent()
        } catch {
            await caching?.invalidateAllPresent()
            throw error
        }
    }

    /// Validate that the tables `schema` declares are already held with the declared
    /// column types, at the stored ledger version; see `Storage.openExisting(schema:)`.
    ///
    /// InMemory keeps each table's declaration in its state, and that declaration is
    /// what typed reads decode by, so there is nothing further to register: this is
    /// validation only. It creates no table, changes no ledger version and records no
    /// undo. InMemory has no per-table owner, so there is no cross-kit refusal.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try schema.validateTableNames()
        try await stateActor.validateExistingSchema(schema)
    }

    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await openExisting(schema: schema)
    }

    /// Whether the exact table name `name` is held; see `Storage.tableExists(_:)`.
    /// Case is significant and the `_storagekit_` refusal is exact: the backend keeps
    /// no internal `_storagekit_*` tables, so the refusal only keeps the question
    /// the same on every backend.
    public func tableExists(_ name: String) async throws -> Bool {
        try validateSQLIdentifier(name)
        if name.hasPrefix(InMemoryStateActor.reservedTablePrefix) {
            throw StorageError.invalidQuery(detail: "reserved table name: \(name)")
        }
        return await stateActor.hasTable(name)
    }

    /// Whether no ledger, ordinary/dataset table or materialized blob/audit table
    /// is held; see `Storage.hasNoTables()`. Reads state without write admission.
    public func hasNoTables() async throws -> Bool {
        await stateActor.hasNoTables()
    }

    public func currentSchemaVersion() async throws -> Int {
        await stateActor.schemaVersion()
    }

    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        await stateActor.schemaVersion(for: kitID)
    }

    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        await stateActor.schemaLedgerVersion(for: kitID)
    }

    /// Move the kit's ledger row; see `Storage.renameSchemaKit(from:to:)`.
    /// Validates both IDs before entering the actor's write-admission queue.
    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try validateKitID(oldKitID)
        try validateKitID(newKitID)
        return await stateActor.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    public func migrate(to schema: SchemaDeclaration) async throws {
        try await open(schema: schema)
    }

    package func runAdmittedLadder(_ schema: SchemaDeclaration) async throws {
        let caching = rowStore as? CachingRowStore
        do {
            try schema.validateTableNames()
            try await stateActor.applyMigrations(schema)
            await caching?.invalidateAllPresent()
        } catch {
            await caching?.invalidateAllPresent()
            throw error
        }
    }
}
