import Foundation
import PersistenceKitSchemaMigrations
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport

extension PreferenceTableMigrationTests {
    @Test("the generic setter refuses the Jev rows; only setJevJudge writes them")
    func jevRowsNeedTheJevSetter() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        let table = EstatePreferenceTable(storage: storage)
        await #expect(throws: JevJudgeSettingError.jevRowNeedsJevSetter) {
            try await table.set(.jevJudgeKey, to: cannedKey, now: fixedNow)
        }
        await #expect(throws: JevJudgeSettingError.jevRowNeedsJevSetter) {
            try await table.set([(.recallEffort, "high"), (.jevJudgeSwitch, "on")], now: fixedNow)
        }
        await #expect(throws: JevJudgeSettingError.jevRowNeedsJevSetter) {
            try await table.importSettings(admission: mintSchemaUpgradeAdmission(), rows: [(.jevJudgeSwitch, "on")], now: fixedNow)
        }
        #expect(try await table.values().isEmpty)
        #expect(try await table.settingsImported() == false)
        #expect(try await auditEvents(storage).isEmpty)
        _ = try await table.setJevJudge(judge: nil, key: cannedKey, clearKey: false, allowPlaintextKey: true, now: fixedNow)
        let audited = try await auditEvents(storage).count
        await #expect(throws: JevJudgeSettingError.jevRowNeedsJevSetter) { try await table.remove(.jevJudgeKey) }
        await #expect(throws: JevJudgeSettingError.jevRowNeedsJevSetter) { try await table.remove(.jevJudgeSwitch) }
        #expect(try await table.value(.jevJudgeKey) == cannedKey)
        #expect(try await auditEvents(storage).count == audited)
    }
}
