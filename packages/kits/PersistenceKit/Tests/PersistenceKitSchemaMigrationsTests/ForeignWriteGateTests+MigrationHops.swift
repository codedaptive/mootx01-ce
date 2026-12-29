import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport

struct InjectedFailure: Error {}

@Suite(.persistenceScratchDirectory)
struct ForeignWriteGateMigrationTests {
    @Test("SQLite: an owner's migration hop inside its block nests and rolls back with it")
    func ownerMigrationHopNests() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("gate.sqlite"))
        try await storage.open(schema: Self.hopV1)
        await #expect(throws: InjectedFailure.self) {
            try await storage.transaction(isolation: .serializable) { _ in
                try await migrateSchema(of: storage, to: Self.hopV2(failing: false), admission: mintSchemaUpgradeAdmission())
                throw InjectedFailure()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "ForeignWriteGateHop") == 1, "the hop's version rolled back")
        #expect(await hasExtraColumn(storage) == false, "the hop's column rolled back")
    }

    @Test("SQLite: a failing migration hop is undone whole, at top level and inside a committing block")
    func failingMigrationHopIsUndoneWhole() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("gate.sqlite"))
        try await storage.open(schema: Self.hopV1)
        await #expect(throws: StorageError.self) { try await migrateSchema(of: storage, to: Self.hopV2(failing: true), admission: mintSchemaUpgradeAdmission()) }
        #expect(try await storage.currentSchemaVersion(for: "ForeignWriteGateHop") == 1)
        #expect(await hasExtraColumn(storage) == false, "a failed top-level hop must leave no column")
        let outerID = UUID()
        try await storage.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.insert(table: "hop_items", values: ["id": .uuid(outerID), "val": .text("outer")])
            do {
                try await migrateSchema(of: storage, to: Self.hopV2(failing: true), admission: mintSchemaUpgradeAdmission())
                Issue.record("the failing hop must throw")
            } catch StorageError.migrationFailed {
            }
        }
        #expect(try await storage.rowStore.query(table: "hop_items").first?["val"] == .text("outer"), "the block's own row commits")
        #expect(try await storage.currentSchemaVersion(for: "ForeignWriteGateHop") == 1)
        #expect(await hasExtraColumn(storage) == false, "a failed hop inside a block must leave no column")
    }

}
