// PostgreSQLBackend+AuditTableExists.swift
//
// The backend half of `PostgreSQLStorage.auditTableExists()`.

import PersistenceKit

extension PostgreSQLBackend {
    /// The `isBaseTable` probe for `_storagekit_audit` on one pool connection,
    /// released on both paths. Reads the catalog only; a closed pool or a server
    /// error is thrown.
    func auditTableExists() async throws -> Bool {
        let conn = try await pool.acquire()
        do {
            let present = try await Self.isBaseTable("_storagekit_audit", connection: conn, logger: logger)
            await pool.release(conn)
            return present
        } catch {
            await pool.release(conn)
            throw error
        }
    }
}
