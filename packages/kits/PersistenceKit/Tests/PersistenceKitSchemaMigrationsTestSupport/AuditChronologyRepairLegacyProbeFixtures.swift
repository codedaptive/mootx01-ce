import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static func auditColumns(_ connection: SQLiteConnection) throws -> [String] {
        try textRows(connection, "SELECT name FROM pragma_table_info('_storagekit_audit')")
    }

    static func auditIndexNames(_ connection: SQLiteConnection) throws -> [String] {
        try textRows(connection,
                     "SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = '_storagekit_audit' ORDER BY name")
    }

    static let auditRowsSQL = #"SELECT rowid || '|' || quote("event_id") || '|' || quote("hlc") || '|' || quote("row_id") FROM "_storagekit_audit" NOT INDEXED ORDER BY rowid"#

    static func ledgerLines(_ connection: SQLiteConnection) throws -> [String] {
        try textRows(connection, #"SELECT "kit_id" || '=' || typeof("applied_at") || ':' || CAST("applied_at" AS TEXT) FROM "_storagekit_migrations" ORDER BY "kit_id""#)
    }

    static func ledgerValue(_ connection: SQLiteConnection, _ kit: String) throws -> String {
        try textRows(connection, "SELECT typeof(\"applied_at\") || ':' || CAST(\"applied_at\" AS TEXT) FROM \"_storagekit_migrations\" WHERE \"kit_id\" = '\(kit)'").first ?? "missing"
    }

    static func schemaObjects(_ connection: SQLiteConnection) throws -> [String] {
        try textRows(connection, "SELECT type || ':' || name || ':' || IFNULL(tbl_name, '') || ':' || IFNULL(sql, '') FROM sqlite_master ORDER BY name, type")
    }

    static func repairOutcome(_ storage: SQLiteStorage, now: Date) async -> Result<AuditChronologyRepairReport, any Error> {
        do {
            return .success(try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: now))
        } catch {
            return .failure(error)
        }
    }

    static func fileBytes(_ url: URL) -> [Data?] {
        [url.path, url.path + "-wal"].map { FileManager.default.contents(atPath: $0) }
    }
}
