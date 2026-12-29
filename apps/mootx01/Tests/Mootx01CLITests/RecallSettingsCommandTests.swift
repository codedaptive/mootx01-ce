// RecallSettingsCommandTests.swift
//
// `mootx01 recall-effort` / `candidate-pick`: an unset setting prints its
// default, a set prints the read-back with the key and writes the estate's
// preferences row, a later show prints the value, and an unknown value is
// refused with the row unchanged. Run against a
// fixture estate database, never a live one.

import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

@Suite("Recall settings commands")
struct RecallSettingsCommandTests {

    @Test("show, set and refuse with the Rust port's words")
    func showSetRefuse() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("recall-settings-cli-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        let table = EstatePreferenceTable(storage: storage)
        // A real estate always carries PersistenceKit's migrations ledger (the
        // estate open creates it); a bare fixture file gets it from `ensure()`.
        try await table.ensure()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        #expect(try await recallSettingOutput(.effort, value: nil, table: table, now: now) == "low (default)")
        #expect(try await recallSettingOutput(.candidatePick, value: nil, table: table, now: now) == "score (default)")
        #expect(try await recallSettingOutput(.effort, value: "ultra", table: table, now: now) == "recall_effort ultra")
        #expect(try await recallSettingOutput(.candidatePick, value: "legacy", table: table, now: now) == "candidate_pick legacy")
        #expect(try await recallSettingOutput(.effort, value: nil, table: table, now: now) == "ultra")
        #expect(try await table.values() == [.recallEffort: "ultra", .recallCandidatePick: "legacy"])
        do {
            _ = try await recallSettingOutput(.effort, value: "max", table: table, now: now)
            Issue.record("an unknown level must be refused")
        } catch {
            #expect("\(error)" == "recall.effort must be low, medium, high or ultra")
        }
        do {
            _ = try await recallSettingOutput(.candidatePick, value: "hit_rate", table: table, now: now)
            Issue.record("an unknown pick must be refused")
        } catch {
            #expect("\(error)" == "recall.candidate_pick must be score or legacy")
        }
        #expect(try await recallSettingOutput(.effort, value: nil, table: table, now: now) == "ultra")
        await storage.close()
    }
}
