// EstatePreferenceTableTests+Rows.swift
// EstatePreferenceTableTests: provisioning the table, row read-back, overwrite and remove (suite declared in EstatePreferenceTableTests.swift).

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
    @Test("provision creates the table; an estate without it reads every row unset")
    func provisionCreatesTheTable() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: OwnerCredentials(ownerIdentifier: "prefs-tests"),
            params: EstateProvisionParams(estateName: "Prefs", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                                          frameworkProfile: "KnowledgeWork", syncMode: .none), now: fixedReferenceTime)
        #expect(try await kit.preferenceTable(for: handle).exists())
        // Born after the move: the import marker is set, so no later upgrade copies the shared
        // settings file's stale values into it; the marker names no preference.
        #expect(try await kit.preferenceTable(for: handle).settingsImported())
        #expect(try await kit.preferenceTable(for: handle).values().isEmpty)

        let bare = EstatePreferenceTable(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        #expect(try await bare.exists() == false)
        #expect(try await bare.values().isEmpty)
        #expect(try await bare.value(.recallEffort) == nil)
        try await bare.remove(.recallEffort)
        #expect(try await bare.exists() == false, "a remove never creates the table")
    }

    @Test("set, read back, overwrite and remove; every row key is stable")
    func rows() async throws {
        let table = EstatePreferenceTable(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await table.set(.recallEffort, to: "high", now: fixedNow)
        try await table.set([(.factJudge, "on"), (.factThresholdMode, "curves")], now: fixedNow)
        #expect(try await table.values() == [.recallEffort: "high", .factJudge: "on", .factThresholdMode: "curves"])
        try await table.set(.recallEffort, to: "low", now: fixedNow)
        #expect(try await table.value(.recallEffort) == "low")
        try await table.remove(.factJudge)
        #expect(try await table.value(.factJudge) == nil)
        #expect(EstatePreferenceRow.allCases.map(\.rawValue) == [
            "recall.effort", "recall.candidate_pick", "fact_extraction.judge", "fact_extraction.threshold_mode",
            "fact_extraction.receipt_bypass", "fact_extraction.extractor_unit", "fact_judge_jev.key", "fact_judge_jev.switch"])
        try await table.set(.factReceiptBypass, to: "on", now: fixedNow)
        #expect(try await table.value(.factReceiptBypass) == "on")
        #expect(!EstatePreferenceRow.movedFromSettings.contains { $0.row == .factReceiptBypass })
        try await table.set(.factExtractorUnit, to: "neural_engine", now: fixedNow)
        #expect(try await table.value(.factExtractorUnit) == "neural_engine")
        #expect(!EstatePreferenceRow.movedFromSettings.contains { $0.row == .factExtractorUnit })
        #expect(EstatePreferenceRow.movedFromSettings.map { "\($0.section).\($0.key)" }
                == EstatePreferenceRow.movedFromSettings.map(\.row.rawValue))
    }

    @Test("a row a later build wrote is skipped")
    func unknownRowSkipped() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let table = EstatePreferenceTable(storage: storage)
        try await table.set(.recallEffort, to: "medium", now: fixedNow)
        _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
            "key": .text("future.row"), "value": .text("x"), "updated_at": .text("2026-10-06T00:00:00Z")], conflictColumns: ["key"])
        #expect(try await table.values() == [.recallEffort: "medium"])
    }
}
