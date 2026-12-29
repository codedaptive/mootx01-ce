// EstatePreferenceTableTests+JevRows.swift
// EstatePreferenceTableTests: the Jev judge setting, its setter-only rows and their audit events (suite declared in EstatePreferenceTableTests.swift).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension EstatePreferenceTableTests {
    @Test("the Jev judge setting is off by default, checks every change first, and never returns the key")
    func jevJudgeSetting() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let table = EstatePreferenceTable(storage: storage)
        #expect(try await table.jevJudgeState() == JevJudgeSettingState(judge: "off", origin: "default", keySet: false))
        // Every refusal writes nothing.
        await #expect(throws: JevJudgeSettingError.nothingToChange) { try await table.setJevJudge(judge: nil, key: nil, clearKey: false, allowPlaintextKey: true, now: fixedNow) }
        await #expect(throws: JevJudgeSettingError.keyAndClear) { try await table.setJevJudge(judge: "on", key: cannedKey, clearKey: true, allowPlaintextKey: true, now: fixedNow) }
        await #expect(throws: JevJudgeSettingError.unknownSwitch) { try await table.setJevJudge(judge: "yes", key: cannedKey, clearKey: false, allowPlaintextKey: true, now: fixedNow) }
        await #expect(throws: JevJudgeSettingError.emptyKey) { try await table.setJevJudge(judge: "on", key: "  \n", clearKey: false, allowPlaintextKey: true, now: fixedNow) }
        await #expect(throws: JevJudgeSettingError.invalidKey) { try await table.setJevJudge(judge: "on", key: "two words", clearKey: false, allowPlaintextKey: true, now: fixedNow) }
        await #expect(throws: JevJudgeSettingError.invalidKey) { try await table.setJevJudge(judge: "on", key: "caf\u{e9}", clearKey: false, allowPlaintextKey: true, now: fixedNow) }
        #expect(try await table.values().isEmpty)
        // A key is stored trimmed; the state shows only that it is set.
        let shown = try await table.setJevJudge(judge: "on", key: " \(cannedKey)\n", clearKey: false, allowPlaintextKey: true, now: fixedNow)
        #expect(shown == JevJudgeSettingState(judge: "on", origin: "setting", keySet: true))
        #expect(!"\(shown) \(shown.line)".contains(cannedKey))
        #expect(shown.line == "jev_judge on (setting); key set")
        #expect(try await table.value(.jevJudgeKey) == cannedKey)
        #expect(try await table.setJevJudge(judge: nil, key: nil, clearKey: true, allowPlaintextKey: true, now: fixedNow)
                == JevJudgeSettingState(judge: "on", origin: "setting", keySet: false))
        #expect(try await table.value(.jevJudgeKey) == nil)
        // A switch row that names nothing reads off, refused. Written straight to
        // the row store: no setter writes a value outside on and off.
        _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
            "key": .text("fact_judge_jev.switch"), "value": .text("maybe"), "updated_at": .text("2026-10-06T00:00:00Z")],
            conflictColumns: ["key"])
        #expect(try await table.jevJudgeState() == JevJudgeSettingState(judge: "off", origin: "refused", keySet: false))
        for error in [JevJudgeSettingError.unknownSwitch, .emptyKey, .invalidKey, .keyAndClear, .nothingToChange,
                      .plaintextKeyRefused, .jevRowNeedsJevSetter] {
            #expect(!error.description.contains(cannedKey))
        }
    }

    @Test("turning Jev on and off, setting and clearing the key each write one audit event with no value")
    func jevWritesAreAudited() async throws {
        let estateID = UUID()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: estateID, backend: .inMemory))
        let table = EstatePreferenceTable(storage: storage)
        // A recall setting raises no audit event.
        try await table.set(.recallEffort, to: "high", now: fixedNow)
        #expect(try await auditEvents(storage).isEmpty)
        let steps: [(judge: String?, key: String?, clear: Bool, reason: String)] = [
            ("on", nil, false, "fact_judge_jev.switch=on"),
            (nil, cannedKey, false, "fact_judge_jev.key=set"),
            ("off", nil, false, "fact_judge_jev.switch=off"),
            (nil, nil, true, "fact_judge_jev.key=cleared"),
        ]
        for (count, step) in steps.enumerated() {
            _ = try await table.setJevJudge(judge: step.judge, key: step.key, clearKey: step.clear,
                                            allowPlaintextKey: true, now: fixedNow.addingTimeInterval(Double(count)))
            let events = try await auditEvents(storage)
            #expect(events.count == count + 1, "one event per change: \(step.reason)")
            let event = try #require(events.last)
            #expect(event.verb == EstatePreferenceTable.jevAuditVerb)
            #expect(event.actor == EstatePreferenceTable.jevAuditActor)
            #expect(event.reason == step.reason)
            #expect(event.estateUuid == estateID && event.rowId == estateID)
            #expect(event.beforeBitmaps! == (0, 0, 0) && event.afterBitmaps == (0, 0, 0))
        }
        let all = try await auditEvents(storage).map { "\($0.verb) \($0.actor) \($0.reason ?? "")" }.joined()
        #expect(!all.contains(cannedKey))
        // Two rows in one change: two events.
        _ = try await table.setJevJudge(judge: "on", key: cannedKey, clearKey: false, allowPlaintextKey: true,
                                        now: fixedNow.addingTimeInterval(10))
        #expect(try await auditEvents(storage).suffix(2).map { $0.reason } == ["fact_judge_jev.switch=on", "fact_judge_jev.key=set"])
        // A refused change writes no event.
        await #expect(throws: JevJudgeSettingError.unknownSwitch) {
            try await table.setJevJudge(judge: "yes", key: nil, clearKey: false, allowPlaintextKey: true, now: fixedNow)
        }
        #expect(try await auditEvents(storage).count == 6)
    }

    @Test("the kit's table names the handle's estate in its audit events")
    func kitTableNamesTheHandlesEstate() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "jev-audit")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let table = try await kit.preferenceTable(for: handle)
        #expect(table.estateID == handle.estateUUID)
        _ = try await table.setJevJudge(judge: "off", key: nil, clearKey: false, allowPlaintextKey: false, now: fixedNow)
        let event = try #require(try await auditEvents(storage).last { $0.verb == EstatePreferenceTable.jevAuditVerb })
        #expect(event.estateUuid == handle.estateUUID && event.rowId == handle.estateUUID)
    }
}
