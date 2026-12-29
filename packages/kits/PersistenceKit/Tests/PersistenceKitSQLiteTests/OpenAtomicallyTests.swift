import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing

@Suite("OpenAtomicallyTests", .persistenceScratchDirectory)
struct OpenAtomicallyTests {
    @Test(arguments: ["fresh", "newer"])
    func openAtomically(_ scenario: String) async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("\(scenario).sqlite"))
        let base = SchemaDeclaration(kitID: "MigrateOwner", version: 1, tables: [
            TableDeclaration(name: "records", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])
        ])
        switch scenario {
        case "fresh":
            try await storage.openAtomically(schema: base)
            #expect(try await storage.currentSchemaVersion(for: "MigrateOwner") == 1)
            #expect(try await storage.tableExists("records"))
        default:
            try await storage.open(schema: SchemaDeclaration(kitID: "newer", version: 3, tables: []))
            let v2 = SchemaDeclaration(kitID: "newer", version: 2, tables: [markerTable])
            let error = await thrownStorageError { try await storage.openAtomically(schema: v2) }
            #expect(error == .schemaMismatch(expected: 2, actual: 3))
            #expect(try await storage.currentSchemaVersion(for: "newer") == 3)
            #expect(try await storage.tableExists("markers") == false)
        }
        await storage.close()
    }

    @Test func admittedOpenAtomicallyIsRefused() async throws {
        let url = PersistenceScratchDirectory.url("admitted.sqlite")
        try rawFixture(at: url, legacyFixture)
        let before = try Data(contentsOf: url)
        let storage = try #require(try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url)))
        let error = await thrownStorageError { try await storage.openAtomically(schema: markerSchema) }
        if case .backendError = error {} else { Issue.record("expected admission refusal, got \(String(describing: error))") }
        await storage.close()
        #expect(try Data(contentsOf: url) == before)
    }

    @Test func nestedOpenAtomicallyConflicts() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("nested.sqlite"))
        try await storage.transaction { _ in
            let error = await thrownStorageError { try await storage.openAtomically(schema: markerSchema) }
            if case .transactionConflict = error {} else { Issue.record("expected transactionConflict, got \(String(describing: error))") }
        }
        #expect(try await storage.tableExists("markers") == false)
        await storage.close()
    }
}
