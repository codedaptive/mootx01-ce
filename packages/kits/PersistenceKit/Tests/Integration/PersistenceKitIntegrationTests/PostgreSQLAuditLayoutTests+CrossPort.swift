@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

extension PostgreSQLAuditLayoutTests {
    @Test func ladderHopSQLIsTheConformanceFixture() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/postgres_audit_layout_conversion.sql")
            .standardizedFileURL
        let file = try String(contentsOf: url, encoding: .utf8)
        let fixture = file.unicodeScalars.last == "\n" ? String(file.unicodeScalars.dropLast()) : file

        let ladder = PostgreSQLStorage.auditLayoutLadder()
        #expect(PostgreSQLStorage.auditLayoutKitID == "persistence-kit-audit")
        #expect(ladder.kitID == PostgreSQLStorage.auditLayoutKitID)
        #expect(ladder.version == 1)
        #expect(ladder.tables.isEmpty, "the ladder declares no tables")
        #expect(ladder.migrations.count == 1)
        let hop = try #require(ladder.migrations.first)
        #expect(hop.fromVersion == 0 && hop.toVersion == 1)
        #expect(hop.operations.count == 1, "the hop is one custom operation")
        guard case .custom(let sqlite, let postgresql)? = hop.operations.first else {
            Issue.record("the hop's operation is a custom operation")
            return
        }
        #expect(sqlite == nil, "the SQLite side has no hop")
        #expect(postgresql == fixture, "the PostgreSQL hop text is the shared fixture")
    }
}
