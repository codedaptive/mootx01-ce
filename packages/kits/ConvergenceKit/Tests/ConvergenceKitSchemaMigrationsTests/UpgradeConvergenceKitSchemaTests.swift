import Testing
import Foundation
import ConvergenceKit
@testable import ConvergenceKitFederation
import ConvergenceKitSchemaMigrations
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations

@Suite("upgradeConvergenceKitSchema")
struct UpgradeConvergenceKitSchemaTests {

    @Test func refusesWithoutAdmissionBeforeAnyStorageCall() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: appSchema)
        try await plantOlderSideSchemas(base)
        let recorder = RecordingStorage(base: base)

        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            _ = try await upgradeConvergenceKitSchema(storage: recorder, admission: nil)
        }

        #expect(recorder.calls == [])
        #expect(try await base.currentSchemaVersion(for: "ConvergenceKit") == 10)
        #expect(try await base.currentSchemaVersion(for: "ConvergenceKitFederation") == 7)
    }

    @Test(arguments: [(StoreKind.sqlite, false), (.inMemory, false), (.sqlite, true)])
    func upgradesOlderSideSchemasWithoutFillingRows(kind: StoreKind, wrapped: Bool) async throws {
        try await withScratchDirectory { directory in
            let base = try await kind.open(in: directory)
            try await plantOlderSideSchemas(base)
            let storage: any Storage = wrapped ? RecordingStorage(base: base) : base

            let upgrades = try await upgradeConvergenceKitSchema(
                storage: storage, admission: mintSchemaUpgradeAdmission())

            #expect(upgrades == [
                ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKit", storedVersion: 10, reachedVersion: 11),
                ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKitFederation", storedVersion: 7, reachedVersion: 8),
            ])
            #expect(try await storage.currentSchemaVersion(for: "ConvergenceKit") == 11)
            #expect(try await storage.currentSchemaVersion(for: "ConvergenceKitFederation") == 8)
            for fence in ["_ck_outbound_fence", "_fed_outbound_fence"] {
                #expect(try await storage.tableExists(fence), "\(fence)")
                #expect(try await storage.rowStore.count(table: fence, where: nil) == 0, "\(fence)")
            }
            for outbox in ["_ck_outbox", "_fed_outbox"] {
                #expect(try await storage.rowStore.count(table: outbox, where: nil) == 1, "\(outbox)")
            }
            await storage.close()
        }
    }

    @Test func readsOnlyTheLedgerAtTheDeclaredVersions() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await CKSideSchema.ensure(storage: base)
        try await FederationStateActor.ensureFedSyncMetaTable(storage: base)
        let recorder = RecordingStorage(base: base)

        let upgrades = try await upgradeConvergenceKitSchema(
            storage: recorder, admission: mintSchemaUpgradeAdmission())

        #expect(upgrades == [
            ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKit", storedVersion: 11, reachedVersion: 11),
            ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKitFederation", storedVersion: 8, reachedVersion: 8),
        ])
        #expect(recorder.calls == [
            "currentSchemaVersion(for:ConvergenceKit)",
            "currentSchemaVersion(for:ConvergenceKitFederation)",
        ])
    }

    @Test func leavesDeclarationsWithoutALedgerRowAlone() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: appSchema)
        let recorder = RecordingStorage(base: base)

        let upgrades = try await upgradeConvergenceKitSchema(
            storage: recorder, admission: mintSchemaUpgradeAdmission())

        #expect(upgrades == [
            ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKit", storedVersion: 0, reachedVersion: 0),
            ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKitFederation", storedVersion: 0, reachedVersion: 0),
        ])
        #expect(recorder.calls == [
            "currentSchemaVersion(for:ConvergenceKit)",
            "currentSchemaVersion(for:ConvergenceKitFederation)",
        ])
        let sideTables = CKSideSchema.declaration.tables + FederationStateActor.fedSyncSchemaDeclaration.tables
        for table in sideTables {
            #expect(try await base.tableExists(table.name) == false, "\(table.name)")
        }
    }
}
