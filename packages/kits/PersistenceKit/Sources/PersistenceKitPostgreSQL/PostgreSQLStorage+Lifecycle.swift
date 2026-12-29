// PostgreSQLStorage+Lifecycle.swift
//
// PostgreSQLStorage open, registration, table probes and close.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLStorage {

    public func open(schema: SchemaDeclaration) async throws {
        let caching = rowStore as? CachingRowStore
        do {
            try schema.validateTableNames()
            try await backend.open(schema: schema)
            await caching?.invalidateAllPresent()
        } catch {
            await caching?.invalidateAllPresent()
            throw postgresRedacted(error, pool.secretForms)
        }
    }

    /// Wait for a known number of observed changes to finish evicting the hot tier,
    /// counted since the storage's invalidator started. Package tests use this
    /// before warming a row, so a preceding write cannot asynchronously evict that
    /// warm entry. Returns false if caching is disabled, `timeout` passes, the
    /// calling task is cancelled, or the invalidator stops before consuming the
    /// requested number of changes.
    package func waitForCacheInvalidations(
        _ count: Int,
        timeout: Duration = .seconds(10)
    ) async -> Bool {
        guard let cacheInvalidator else { return false }
        return await cacheInvalidator.waitForConsumedChanges(count, timeout: timeout)
    }

    /// Validate and register an existing schema without DDL or any write; see
    /// `Storage.openExisting(schema:)`. Registration follows PostgreSQL's own merge
    /// rule (`PostgreSQLBackend.mergedDeclarations`). All SQL identifiers, then the
    /// kit ID, are validated before backend work. A refusal changes no database
    /// state. Evicts this storage's present-read cache on success or failure, as
    /// `open(schema:)` does: a row cached before the registration was read without
    /// a declaration, and reads now decode by the registered types, so a surviving
    /// entry would answer with the old decoding. Emits no `TableChange`.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try await registerExisting(schema, checkingLayout: true)
    }

    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await registerExisting(schema, checkingLayout: false)
    }

    private func registerExisting(_ schema: SchemaDeclaration, checkingLayout: Bool) async throws {
        let caching = rowStore as? CachingRowStore
        do {
            try schema.validateTableNames()
            try await backend.openExistingSchema(schema, checkingLayout: checkingLayout)
            await caching?.invalidateAllPresent()
        } catch {
            await caching?.invalidateAllPresent()
            throw postgresRedacted(error, pool.secretForms)
        }
    }

    public func tableExists(_ name: String) async throws -> Bool {
        try await withPostgresRedaction(pool.secretForms) { try await backend.tableExists(name) }
    }

    public func hasNoTables() async throws -> Bool {
        try await withPostgresRedaction(pool.secretForms) { try await backend.hasNoTables() }
    }

    public func close() async {
        cacheInvalidator?.cancel()
        backend.observerRegistry.finish()
        await pool.close()
    }
}
