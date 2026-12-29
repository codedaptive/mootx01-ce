import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import Testing

@Suite(.scratchDirectory)
struct PreferenceTableMigrationAdmissionTests {
    let storage = MigrationRecordingStorage(InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory)))

    @Test(arguments: [false, true])
    func preferenceTableMigrationRunRefusesBeforeSettingsRead(admitted: Bool) async throws {
        let directory = TestScratch.directory
        let url = directory.appendingPathComponent("config.json")
        try Data("not json".utf8).write(to: url)
        let table = EstatePreferenceTable(storage: storage)
        storage.reset()
        let admission = admitted ? mintSchemaUpgradeAdmission() : nil
        try await expectRefusal(admitted) {
            _ = try await PreferenceTableMigration.movedValues(settingsDirectory: directory, table: table, admission: admission)
        }
        try await expectRefusal(admitted) {
            _ = try await PreferenceTableMigration.run(settingsDirectory: directory, table: table,
                                                        admission: admission, now: fixedNow) { true }
        }
        #expect(try Data(contentsOf: url) == Data("not json".utf8))
    }

    @Test(arguments: [false, true])
    func importIntoRefusesBeforePreferenceReads(admitted: Bool) async throws {
        let table = EstatePreferenceTable(storage: storage)
        storage.reset()
        try await expectRefusal(admitted) {
            _ = try await PreferenceTableMigration.importInto(table, admission: admitted ? mintSchemaUpgradeAdmission() : nil,
                                                             values: [.recallEffort: "high"], now: fixedNow)
        }
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        let rows = try await PreferenceTableMigration.importInto(table, admission: mintSchemaUpgradeAdmission(),
                                                                 values: [.recallEffort: "high"], now: fixedNow)
        #expect(rows == [.recallEffort])
        #expect(try await table.value(.recallEffort) == "high")
    }

    @Test(arguments: [false, true])
    func manifestPreferenceFoldRefusesBeforeManifestReads(admitted: Bool) async throws {
        let table = EstatePreferenceTable(storage: storage)
        storage.reset()
        try await expectRefusal(admitted) {
            _ = try await ManifestPreferenceFold.run(storage: storage, admission: admitted ? mintSchemaUpgradeAdmission() : nil,
                                                      table: table, now: fixedNow)
        }
    }

    private func expectRefusal(_ admitted: Bool, operation: () async throws -> Void) async throws {
        if admitted {
            await #expect(throws: PreferenceTableMigrationError.migrationRequired(cause: .unstamped)) {
                try await operation()
            }
            #expect(storage.calls.contains("currentSchemaVersion:GLKEstateFormat"))
            #expect(storage.calls.allSatisfy { ["currentSchemaVersion:GLKEstateFormat", "openExisting:GLKEstateFormat",
                                                 "rowStore", "query:glk_estate_format"].contains($0) })
        } else {
            await #expect(throws: SchemaUpgradeNotAdmitted.self) { try await operation() }
            #expect(storage.calls.isEmpty)
        }
        storage.reset()
    }
}
