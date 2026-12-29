import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import PersistenceKitSchemaMigrationsTestSupport
import Testing

struct MigrateSchemaInMemoryCreatesTests {
    enum Scenario: CaseIterable { case newStore, newKit, tableWithoutRow, current }

    @Test(arguments: SchemaEntryFixture.Entry.allCases)
    func noCreation(_ entry: SchemaEntryFixture.Entry) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await entry.checkNoCreation(on: storage)
        let tables = await storage.stateActor.state.tables
        #expect(tables["entry_base"]?.declaredIndexes.isEmpty == true)
        #expect(tables["entry_rows"] == nil)
        await storage.close()
    }

    @Test(arguments: Scenario.allCases)
    func migrate(_ scenario: Scenario) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        switch scenario {
        case .newStore: break
        case .newKit, .tableWithoutRow:
            try await storage.open(schema: SchemaDeclaration(
                kitID: "Owner", version: 3, tables: scenario == .newKit ? [] : [SchemaEntryFixture.added]))
        case .current:
            try await storage.open(schema: SchemaEntryFixture.initial)
        }
        let target = SchemaDeclaration(kitID: "EntryKit", version: 1, tables: [SchemaEntryFixture.added], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "entry_rows")])
        ])
        if scenario == .tableWithoutRow {
            await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: "EntryKit", storedVersion: 0, declaredVersion: 1)) {
                try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
            }
            #expect(try await storage.schemaLedgerVersion(for: "EntryKit") == .version(0))
            #expect(try await storage.currentSchemaVersion(for: "Owner") == 3)
        } else {
            try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
            #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 1)
        }
        #expect(try await storage.tableExists("entry_rows") == (scenario != .current))
        await storage.close()
    }
}
