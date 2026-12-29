@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension StorageLayoutLedgerSQLiteTests {

    @Test func oldShapeAuditTableReopensWithDoubleQuotedStringsOff() async throws {
        let dbURL = PersistenceScratchDirectory.url("old-shape.sqlite")
        try AuditRepairFixtures.copyHistoricalFixture("old_shape", to: dbURL)
        let physical: Int64 = 1_000_000_000_000

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        try await storage.open(schema: Self.notesSchema)
        let connection = await storage.backend.connection

        let backfill = try int64Row(
            connection,
            "SELECT \"physical_time\", \"logical_count\", \"node_id\" FROM \"_storagekit_audit\" WHERE \"event_id\" = 'e0'",
            columns: 3)
        #expect(backfill == [physical, 3, 7], "the backfill must decode the packed value; got \(backfill)")

        let secondBackfill = try int64Row(
            connection,
            "SELECT \"physical_time\", \"logical_count\", \"node_id\" FROM \"_storagekit_audit\" WHERE \"event_id\" = 'e1'",
            columns: 3)
        #expect(secondBackfill == [42, 1, 2], "the backfill must decode each packed value; got \(secondBackfill)")

        let packedIndexes = try int64Row(
            connection,
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name IN ('_storagekit_audit_row_hlc', '_storagekit_audit_hlc')",
            columns: 1)
        #expect(packedIndexes == [0], "upgrade must drop both packed-column indexes; the count is \(packedIndexes)")

        let chrono = try int64Row(
            connection,
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name IN ('_storagekit_audit_row_chrono', '_storagekit_audit_chrono')",
            columns: 1)
        #expect(chrono == [2], "upgrade must create both chronological indices")

        try connection.exec("ALTER TABLE \"notes\" RENAME COLUMN \"extra\" TO \"extra_renamed\"")
        try connection.exec("ALTER TABLE \"notes\" DROP COLUMN \"extra_renamed\"")
        try connection.exec("VACUUM")
        await storage.close()
    }

    static let notesSchema = SchemaDeclaration(
        kitID: "DQSOffNotes", version: 1,
        tables: [TableDeclaration(name: "notes", columns: [.uuid("id"), .text("extra")], primaryKey: ["id"])]
    )

    func int64Row(_ connection: SQLiteConnection, _ sql: String, columns: Int32) throws -> [Int64] {
        let stmt = try connection.prepare(sql)
        defer { stmt.finalize() }
        guard try stmt.step() else { return [] }
        return (0..<columns).map { stmt.columnInt64($0) }
    }
}
