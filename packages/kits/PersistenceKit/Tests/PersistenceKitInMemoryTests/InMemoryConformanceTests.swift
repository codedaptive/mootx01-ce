import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory
import PersistenceKitConformance

struct InMemoryConformanceTests {
    private func makeRunner() -> ConformanceRunner {
        ConformanceRunner(backendName: "InMemory", supportsUndeclaredTables: false, marker: { storage, change in
            guard let storage = storage as? InMemoryStorage else {
                Issue.record("Unexpected conformance backend")
                return
            }
            await storage.observerRegistry.notify(change)
        }, migrate: { storage, schema in
            let memory = try #require(storage as? InMemoryStorage)
            try await memory.runAdmittedLadder(schema)
        }) {
            InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .inMemory
            ))
        }
    }

    @Test func allFixtures() async throws {
        try await makeRunner().runAll()
    }

    @Test func textPredicateFixtures() async throws {
        try await makeRunner().textPredicateFixtures()
    }

    @Test func bitmapCastFixtures() async throws {
        try await makeRunner().bitmapCastFixtures()
    }

    @Test(arguments: KitAdmissionCase.rows)
    func openExistingAndKitAdmission(_ scenario: KitAdmissionCase, migrate: Bool) async throws {
        try await scenario.check(makeRunner().factory(), migrate: migrate)
    }

    @Test func schemaFirewall() async throws {
        let storage = try await makeRunner().factory()
        try await checkSchemaFirewall(storage) {
            try await storage.currentSchemaVersion(for: "k")
        }
    }

    @Test func countGroupedFixtures() async throws {
        try await makeRunner().countGroupedFixtures()
    }


    @Test func noKeyRowIdInsertUpdateDeleteShareOneKey() async throws {
        try await makeRunner().noKeyRowIdInsertUpdateDeleteShareOneKey()
    }

    @Test func noKeyDuplicateRowIdInsertsBothKeyedByRowId() async throws {
        try await makeRunner().noKeyDuplicateRowIdInsertsBothKeyedByRowId()
    }

    @Test func noKeyUpsertKeysFromRowId() async throws {
        try await makeRunner().noKeyUpsertKeysFromRowId()
    }

    @Test func noKeyUndecodableRowIdInsertMintsKey() async throws {
        try await makeRunner().noKeyUndecodableRowIdInsertMintsKey()
    }

    @Test func noKeyNoRowIdKeepsS45Rule() async throws {
        try await makeRunner().noKeyNoRowIdKeepsS45Rule()
    }


    @Test func updateCarriesPostUpdateKey() async throws {
        try await makeRunner().updateCarriesPostUpdateKey()
    }

    @Test func compositeKeyKeysFromFirstColumn() async throws {
        try await makeRunner().compositeKeyKeysFromFirstColumn()
    }

    @Test func noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange() async throws {
        try await makeRunner().noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange()
    }

    @Test func noKeyUpsertWithoutRowIdKeysFromStoredRowId() async throws {
        try await makeRunner().noKeyUpsertWithoutRowIdKeysFromStoredRowId()
    }

    @Test func noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange() async throws {
        try await makeRunner().noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange()
    }

    @Test func noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId() async throws {
        try await makeRunner().noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId()
    }

    @Test func upsertThatChangesNothingRecordsNoChange() async throws {
        try await makeRunner().upsertThatChangesNothingRecordsNoChange()
    }

    @Test func upsertWithIdenticalValuesStillRecordsChange() async throws {
        try await makeRunner().upsertWithIdenticalValuesStillRecordsChange()
    }
}
