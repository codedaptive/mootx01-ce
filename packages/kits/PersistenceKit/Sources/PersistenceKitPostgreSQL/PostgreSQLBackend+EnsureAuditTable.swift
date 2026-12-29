import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {
    package static func ensureAuditTable(_ conn: PostgresConnection, logger: Logger) async throws {
        try await conn.executeSimple("""
            CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
              "event_id" TEXT NOT NULL,
              "hlc" BIGINT NOT NULL,
              "physical_time" BIGINT NOT NULL,
              "logical_count" BIGINT NOT NULL,
              "node_id" BIGINT NOT NULL,
              "estate_uuid" TEXT NOT NULL,
              "row_id" TEXT NOT NULL,
              "verb" TEXT NOT NULL,
              "before_adjective" BIGINT,
              "before_operational" BIGINT,
              "before_provenance" BIGINT,
              "after_adjective" BIGINT NOT NULL,
              "after_operational" BIGINT NOT NULL,
              "after_provenance" BIGINT NOT NULL,
              "before_lattice_anchor" BIGINT,
              "after_lattice_anchor" BIGINT NOT NULL,
              "before_lattice_qid" BIGINT,
              "after_lattice_qid" BIGINT NOT NULL DEFAULT 0,
              "actor" TEXT NOT NULL,
              "reason" TEXT,
              PRIMARY KEY ("event_id", "hlc")
            )
            """, logger: logger)
        let missingColumn = StorageError.backendUnavailable(
            reason: "PostgreSQL audit chronology columns missing; run `mootx01 upgrade` for the hlc_packed layout")
        try await conn.executeSimple(
            "CREATE INDEX IF NOT EXISTS \"_storagekit_audit_row_chrono\" ON \"_storagekit_audit\" (\"row_id\", \"physical_time\", \"logical_count\", \"node_id\")",
            logger: logger, undefinedColumn: missingColumn)
        try await conn.executeSimple(
            "CREATE INDEX IF NOT EXISTS \"_storagekit_audit_chrono\" ON \"_storagekit_audit\" (\"physical_time\", \"logical_count\", \"node_id\")",
            logger: logger, undefinedColumn: missingColumn)
    }
}
