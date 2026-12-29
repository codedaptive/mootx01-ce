import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    package func acquireOpenLock() async throws -> PostgresConnection {
        let conn = try await pool.acquire()
        do {
            try await conn.executeSimple("SELECT pg_advisory_lock(\(Self.estateOpenLockKey))", logger: logger)
        } catch {
            await pool.release(conn)
            throw error
        }
        return conn
    }

    func open(schema: SchemaDeclaration) async throws {
        let conn = try await acquireOpenLock()
        do {
            try await openSchema(schema, connection: conn)
        } catch {
            await releaseOpenLock(conn)
            throw error
        }
        await releaseOpenLock(conn)
    }

    package func openSchema(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        try await refuseOldStorageLayout(connection: conn)
        let creating = try await hasNoTables(connection: conn)
        if creating {
            let rows = try await conn.executeParameterized(
                """
                SELECT DISTINCT n.nspname::text AS name FROM pg_catalog.pg_namespace n
                JOIN pg_catalog.pg_class c ON c.relnamespace = n.oid
                WHERE c.relkind IN ('r','p','v','m','S','f','i','I')
                """,
                bindings: [], logger: logger)
            for try await row in rows {
                if isEstateIDSchemaName(try row.makeRandomAccess()["name"].decode(String.self, context: .default)) {
                    throw StorageLayoutLedger.requiresMigration(storedVersion: 0)
                }
            }
            try await ensureLayoutLedger(connection: conn)
            try await Self.ensureAuditTable(conn, logger: logger)
            try await Self.ensureBlobTable(conn)
            try await ensureRejectMutationFunction(connection: conn)
            try await stampStorageLayout(connection: conn)
        } else if try await auditTableIsPacked(connection: conn) {
            throw StorageError.backendUnavailable(reason: Self.auditPackedLayoutRefusal)
        }
        try await openKit(schema, connection: conn)
        schemaDeclaration = Self.mergedDeclarations(schemaDeclaration, schema)
    }

    private func openKit(_ schema: SchemaDeclaration, connection conn: PostgresConnection) async throws {
        let stored = try await ledgerVersion(kitID: schema.kitID, connection: conn)
        try schema.refuseKitVersionConflict(
            stored: stored,
            declaredTablePresent: stored == nil ? try await declaredTablePresent(schema, connection: conn) : false)
        if let stored {
            try schema.requireFrozenVersion(stored)
            return
        }
        try await createDeclaredTables(schema, connection: conn)
        try await recordKitVersion(schema.version, kitID: schema.kitID, connection: conn)
        try await createDeclaredIndices(schema, connection: conn)
    }

    package func releaseOpenLock(_ conn: PostgresConnection) async {
        do {
            try await conn.executeSimple("SELECT pg_advisory_unlock(\(Self.estateOpenLockKey))", logger: logger)
            await pool.release(conn)
        } catch {
            await pool.discard(conn)
        }
    }
    package func ensureLayoutLedger(connection conn: PostgresConnection) async throws {
        try await conn.executeSimple("""
            CREATE TABLE IF NOT EXISTS "_storagekit_meta" (
              "key" TEXT PRIMARY KEY,
              "value" TEXT NOT NULL
            )
            """, logger: logger)
    }
}
