import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct EmptySQLiteLayoutUpgradeTests {
    @Test func anEmptyFileStaysNewUntilTheNextOpenCreatesIt() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        #expect(FileManager.default.createFile(atPath: url.path, contents: nil))
        let storage = try makePlaintextSQLiteStorage(url)
        let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.fromVersion == 0)
        #expect(report.toVersion == 0)
        #expect(report.archivedRelations.isEmpty)
        #expect(try await storage.hasNoTables())
        try await storage.open(schema: SchemaDeclaration(kitID: "k", version: 1, tables: []))
        #expect(try await storage.currentSchemaVersion(for: StorageLayoutLedger.kitID) == StorageLayoutLedger.version)
        await storage.close()
    }
}
