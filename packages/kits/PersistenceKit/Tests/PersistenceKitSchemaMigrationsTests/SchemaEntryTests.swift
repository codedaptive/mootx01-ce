import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitTestSupport
import Testing

struct SchemaEntryTests {
    enum Backend: CaseIterable { case memory, none }

    @Test(arguments: Backend.allCases, [false, true])
    func migrate(backend: Backend, admitted: Bool) async throws {
        let storage: any Storage = switch backend {
        case .memory: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        case .none: BackendlessStorage()
        }
        if admitted && backend == .memory {
            try await SchemaEntryFixture.checkHop(storage)
            return
        }
        try await storage.open(schema: SchemaEntryFixture.initial)
        if admitted {
            await #expect(throws: StorageError.featureGated(feature: "migrateSchema")) {
                try await migrateSchema(of: storage, to: SchemaEntryFixture.target, admission: mintSchemaUpgradeAdmission())
            }
        } else {
            await #expect(throws: SchemaUpgradeNotAdmitted.self) {
                try await migrateSchema(of: storage, to: SchemaEntryFixture.target, admission: nil)
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 1)
        if backend == .memory {
            #expect(try await !storage.tableExists("entry_rows"))
        }
        await storage.close()
    }

    enum LayoutCase: CaseIterable { case noAdmissionMemory, noAdmissionBackendless, backendless, memory, wrappedMemory }

    @Test(arguments: LayoutCase.allCases)
    func layoutUpgradeCases(_ scenario: LayoutCase) async throws {
        let storage: any Storage = switch scenario {
        case .noAdmissionBackendless, .backendless: BackendlessStorage()
        case .noAdmissionMemory, .memory:
            InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        case .wrappedMemory:
            BlockHandleOnlyStorage(wrapping: InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        }
        if scenario == .noAdmissionBackendless || scenario == .backendless {
            try await storage.open(schema: SchemaEntryFixture.initial)
        }
        switch scenario {
        case .noAdmissionMemory, .noAdmissionBackendless:
            await #expect(throws: SchemaUpgradeNotAdmitted.self) {
                try await upgradeStorageLayout(of: storage, admission: nil)
            }
        case .backendless:
            await #expect(throws: StorageError.featureGated(feature: "migrateSchema")) {
                try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            }
        case .memory, .wrappedMemory:
            let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            #expect(report.fromVersion == 1)
            #expect(report.toVersion == 1)
            #expect(report.archivedRelations.isEmpty)
        }
        if scenario == .memory || scenario == .wrappedMemory || scenario == .noAdmissionMemory {
            #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 0)
            #expect(try await storage.hasNoTables())
            #expect(try await storage.schemaLedgerVersion(for: "persistence-kit-layout") == .absent)
        } else {
            #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 1)
        }
        await storage.close()
    }

    enum LadderRefusal: CaseIterable { case storedAboveDeclared, tablesWithoutRow }

    @Test(arguments: LadderRefusal.allCases)
    func inMemoryLadderRefusesBeforeAnyChange(_ refusal: LadderRefusal) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owned = TableDeclaration(name: "owned_rows", columns: [.text("id")], primaryKey: ["id"])
        let fresh = TableDeclaration(name: "fresh_rows", columns: [.text("id")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(kitID: "Owner", version: 3, tables: [owned]))
        _ = try await storage.rowStore.insert(table: "owned_rows", values: ["id": .text("kept")])
        let (schema, expected): (SchemaDeclaration, StorageError) = switch refusal {
        case .storedAboveDeclared:
            (SchemaDeclaration(kitID: "Owner", version: 2, tables: [owned, fresh]),
             .schemaMismatch(expected: 2, actual: 3))
        case .tablesWithoutRow:
            (SchemaDeclaration(kitID: "Other", version: 1, tables: [owned, fresh], migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "owned_rows")])
            ]), .frozenSchemaRequiresMigration(kitID: "Other", storedVersion: 0, declaredVersion: 1))
        }
        await #expect(throws: expected) {
            try await migrateSchema(of: storage, to: schema, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await storage.currentSchemaVersion() == 3)
        #expect(try await storage.schemaLedgerVersion(for: "Owner") == .version(3))
        #expect(try await storage.schemaLedgerVersion(for: "Other") == .version(0))
        #expect(try await storage.rowStore.query(table: "owned_rows").count == 1)
        #expect(try await !storage.tableExists("fresh_rows"))
        await storage.close()
    }
}
