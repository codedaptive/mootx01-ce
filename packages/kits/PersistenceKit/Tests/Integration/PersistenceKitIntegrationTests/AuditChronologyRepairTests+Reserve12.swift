@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditChronologyRepairTestsIntegration {


    @Test func historicalReserve12FixtureRepairsExactly() async throws {
        let source = try AuditRepairFixtures.conformanceURL("reserve12")
        try #require(FileManager.default.fileExists(atPath: source.path),
                     "NEW VECTOR missing: Tests/Conformance/historical_reserve12.flat.sqlite is not checked in; the reserve-12 fixture must be generated and committed before this gate can run")
        let sourceBytes = try #require(FileManager.default.contents(atPath: source.path))
        try #require(sourceBytes.count >= 100, "the fixture must hold a complete 100-byte file header; it has \(sourceBytes.count) bytes")

        #expect(Array(sourceBytes.prefix(16)) == Array("SQLite format 3\0".utf8),
                "the fixture must be plaintext SQLite, with the 16-byte magic at offset 0")
        #expect(sourceBytes[20] == 12, "header byte 20, the reserved bytes per page, must be 12; got \(sourceBytes[20])")
        let rawPageSize = Int(sourceBytes[16]) << 8 | Int(sourceBytes[17])
        let pageSize = rawPageSize == 1 ? 65_536 : rawPageSize
        let pageCount = (28..<32).reduce(0) { $0 << 8 | Int(sourceBytes[$1]) }
        #expect(sourceBytes.count == pageSize * pageCount,
                "the file must be exactly \(pageCount) pages of \(pageSize) bytes; it is \(sourceBytes.count) bytes")

        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.copyHistoricalFixture("reserve12", to: url)
        #expect(FileManager.default.contents(atPath: url.path) == sourceBytes,
                "the scratch copy must hold the checked-in bytes exactly")

        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let handle = try #require(connection.handle, "the repair connection has no handle")
        let cipher = try AuditRepairFixtures.textRows(connection, "PRAGMA cipher_version").joined()
        print("pk-reserve12 engine: sqlite_version=\(String(cString: sqlite3_libversion())) sqlite_source_id=\(String(cString: sqlite3_sourceid())) cipher_version=\(cipher)")
        let dqsBefore = try AuditRepairFixtures.dqsState(handle)
        #expect(dqsBefore.dml == 0 && dqsBefore.ddl == 0,
                "the pre-repair read must be DQS-off; it reports dml=\(dqsBefore.dml) ddl=\(dqsBefore.ddl)")

        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        #expect(Set(AuditRepairFixtures.splitColumnNames).isDisjoint(with: columnsBefore),
                "the old shape lacks all three split columns; columns are \(columnsBefore)")
        #expect(columnsBefore.contains("reason"), "the old shape keeps the nullable reason column; columns are \(columnsBefore)")
        let reasonCount = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM \"_storagekit_audit\" WHERE \"reason\" IS NOT NULL")
        #expect(reasonCount == 0, "every reason must be NULL before repair; \(reasonCount) rows are not")

        let storedDDL = try AuditRepairFixtures.textRows(connection, """
            SELECT sql FROM sqlite_master WHERE type = 'index' AND name IN ('\(AuditRepairFixtures.chronoIndexName)', '\(AuditRepairFixtures.rowChronoIndexName)') ORDER BY name
            """)
        #expect(storedDDL == [AuditRepairFixtures.chronoDDL, AuditRepairFixtures.rowChronoDDL],
                "both chronological indexes must hold the stored DDL of the old recipe; got \(storedDDL)")
        let indexesBefore = try AuditRepairFixtures.auditIndexNames(connection)
        #expect(Set(AuditRepairFixtures.chronoIndexNames + AuditRepairFixtures.packedIndexNames).isSubset(of: indexesBefore),
                "the old shape holds both chronological and both packed indexes; indexes are \(indexesBefore)")
        let contentBefore = try AuditRepairFixtures.textRows(connection, AuditRepairFixtures.reserve12ContentSQL)
        #expect(contentBefore == AuditRepairFixtures.reserve12Content,
                "the known rows must hold their fixed content and packed integers before repair; got \(contentBefore)")
        let ledgerBefore = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM sqlite_master WHERE name = '_storagekit_migrations'")
        #expect(ledgerBefore == 0, "the fixture must have no migration ledger; \(ledgerBefore) exist")

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 2, "both rows lack their split tuple; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes == AuditRepairFixtures.chronoIndexNames,
                "both chronological indexes are stale, reported in lexical order; got \(report.rebuiltIndexes)")

        let row1 = try #require(UUID(uuidString: "0000000A-0000-4000-8000-000000000001"))
        let row2 = try #require(UUID(uuidString: "0000000A-0000-4000-8000-000000000002"))
        let split1 = try AuditRepairFixtures.splitValues(connection, row1)
        #expect(split1 == [1_000_000_000_000, 3, 7], "row 1 must restore its tuple from the packed value; got \(split1)")
        let split2 = try AuditRepairFixtures.splitValues(connection, row2)
        #expect(split2 == [42, 1, 2], "row 2 must restore its tuple from the packed value; got \(split2)")

        let columnsAfter = try AuditRepairFixtures.auditColumns(connection)
        #expect(Set(AuditRepairFixtures.splitColumnNames + ["reason"]).isSubset(of: columnsAfter),
                "the repair must leave the split columns and reason on the table; columns are \(columnsAfter)")
        let indexesAfter = try AuditRepairFixtures.auditIndexNames(connection)
        #expect(Set(AuditRepairFixtures.packedIndexNames).isDisjoint(with: indexesAfter),
                "the repair must drop both packed indexes; indexes are \(indexesAfter)")
        let contentAfter = try AuditRepairFixtures.textRows(connection, AuditRepairFixtures.reserve12ContentSQL)
        #expect(contentAfter == contentBefore,
                "event, row and packed identities must stay as they were; got \(contentAfter)")
        let ledgerAfter = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM sqlite_master WHERE name = '_storagekit_migrations'")
        #expect(ledgerAfter == 0, "the repair must not create the migration ledger; \(ledgerAfter) exist")

        let chronoColumns = try AuditRepairFixtures.textRows(connection, "SELECT name FROM pragma_index_info('\(AuditRepairFixtures.chronoIndexName)') ORDER BY seqno")
        #expect(chronoColumns == ["physical_time", "logical_count", "node_id"],
                "the rebuilt chronological index must cover the shipped columns; it covers \(chronoColumns)")
        let rowChronoColumns = try AuditRepairFixtures.textRows(connection, "SELECT name FROM pragma_index_info('\(AuditRepairFixtures.rowChronoIndexName)') ORDER BY seqno")
        #expect(rowChronoColumns == ["row_id", "physical_time", "logical_count", "node_id"],
                "the rebuilt row chronological index must cover the shipped columns; it covers \(rowChronoColumns)")
        for index in AuditRepairFixtures.chronoIndexNames {
            let mismatches = try AuditRepairFixtures.mismatchCount(connection, index: index)
            #expect(mismatches == 0, "\(index) must agree with the table after repair; \(mismatches) entries differ")
            let covering = try AuditRepairFixtures.usesCoveringIndex(connection, index)
            #expect(covering, "the covering plan must read \(index) after repair")
        }
        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "integrity_check must pass after repair; got \(integrity)")
        let dqsAfter = try AuditRepairFixtures.dqsState(handle)
        #expect(dqsAfter.dml == 0 && dqsAfter.ddl == 0,
                "the repair connection must stay DQS-off; it reports dml=\(dqsAfter.dml) ddl=\(dqsAfter.ddl)")

        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        let bytesBefore = AuditRepairFixtures.fileBytes(url)
        let repeated = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(repeated.rowsRepaired == 0 && repeated.rebuiltIndexes.isEmpty,
                "a repaired estate reports nothing; got \(repeated.rowsRepaired) and \(repeated.rebuiltIndexes)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a repeated repair must write nothing; \(before) became \(after)")
        #expect(AuditRepairFixtures.fileBytes(url) == bytesBefore, "a repeated repair must not write the estate file")

        observer.close()
        await storage.close()
        #expect(FileManager.default.contents(atPath: source.path) == sourceBytes,
                "the checked-in fixture must stay byte-identical; the test works on the scratch copy only")
    }
}
