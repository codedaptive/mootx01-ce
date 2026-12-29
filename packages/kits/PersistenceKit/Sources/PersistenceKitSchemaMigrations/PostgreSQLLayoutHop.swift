import Logging
import PersistenceKit
import PersistenceKitPostgreSQL
@preconcurrency import PostgresNIO

struct PostgreSQLLayoutHop: Sendable {
    let logger = Logger(label: "storagekit.postgres.layout")
    let storage: PostgreSQLStorage

    func convertAudit(_ conn: PostgresConnection) async throws {
        if try await storage.backend.auditTableIsPacked(connection: conn) {
            try await storage.backend.runLadder(PostgreSQLStorage.auditLayoutLadder(), connection: conn, withinLayout: true)
            return
        }
        try await conn.executeSimple("""
            ALTER TABLE IF EXISTS "_storagekit_audit"
              ADD COLUMN IF NOT EXISTS "reason" TEXT,
              ADD COLUMN IF NOT EXISTS "before_lattice_qid" BIGINT,
              ADD COLUMN IF NOT EXISTS "after_lattice_qid" BIGINT NOT NULL DEFAULT 0
            """, logger: logger)
        try await conn.executeSimple(#"DROP INDEX IF EXISTS "_storagekit_audit_row_hlc""#, logger: logger)
    }
}
