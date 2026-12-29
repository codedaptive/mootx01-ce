// PreferenceTableRowTests.swift
//
// `mootx01 preference get|set` for the fact chain's two preferences-table rows
// (`fact_extraction.judge`, `fact_extraction.threshold_mode`): unset prints
// `default`, a set writes the row and prints it read back, a value the row
// does not take is refused and writes nothing, and a
// key that is not a table row is left to the other preference paths. Run
// against a fixture estate database.
// The per-kind quality levels (`fact_extraction.level.<kind>`) read 90 when
// unset, set and read back, and refuse an unknown kind or level, writing nothing.

import ArgumentParser
import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

@Suite("Preference table rows")
struct PreferenceTableRowTests {

    @Test("get, set and refuse the two fact chain rows")
    func getSetRefuse() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("preference-rows-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        let table = EstatePreferenceTable(storage: storage)
        // A real estate always carries PersistenceKit's migrations ledger (the
        // estate open creates it); a bare fixture file gets it from `ensure()`.
        try await table.ensure()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        #expect(try await preferenceTableRowOutput("fact_extraction.judge", value: nil, table: table, now: now) == "default")
        #expect(try await preferenceTableRowOutput("fact_extraction.judge", value: "on", table: table, now: now)
                == "fact_extraction.judge on")
        #expect(try await preferenceTableRowOutput("fact_extraction.threshold_mode", value: "curves", table: table, now: now)
                == "fact_extraction.threshold_mode curves")
        #expect(try await preferenceTableRowOutput("fact_extraction.judge", value: nil, table: table, now: now) == "on")
        #expect(try await table.value(.factThresholdMode) == "curves")
        do {
            _ = try await preferenceTableRowOutput("fact_extraction.judge", value: "yes", table: table, now: now)
            Issue.record("a value the row does not take must be refused")
        } catch let error as ValidationError {
            #expect(error.message == "invalid value 'yes' for 'fact_extraction.judge'; allowed: on, off")
        }
        #expect(try await table.value(.factJudge) == "on")
        #expect(try await preferenceTableRowOutput("consolidation", value: "off", table: table, now: now) == nil)
        // The receipt bypass row: unset prints `default` (off), on and off are taken, anything else refused.
        #expect(try await preferenceTableRowOutput("fact_extraction.receipt_bypass", value: nil, table: table, now: now) == "default")
        #expect(try await preferenceTableRowOutput("fact_extraction.receipt_bypass", value: "on", table: table, now: now)
                == "fact_extraction.receipt_bypass on")
        do {
            _ = try await preferenceTableRowOutput("fact_extraction.receipt_bypass", value: "yes", table: table, now: now)
            Issue.record("a value the row does not take must be refused")
        } catch let error as ValidationError {
            #expect(error.message == "invalid value 'yes' for 'fact_extraction.receipt_bypass'; allowed: on, off")
        }
        #expect(try await table.value(.factReceiptBypass) == "on")
        // The extractor unit row: unset prints `default` (gpu), gpu and neural_engine taken, anything else refused.
        #expect(try await preferenceTableRowOutput("fact_extraction.extractor_unit", value: nil, table: table, now: now) == "default")
        #expect(try await preferenceTableRowOutput("fact_extraction.extractor_unit", value: "neural_engine", table: table, now: now)
                == "fact_extraction.extractor_unit neural_engine")
        do {
            _ = try await preferenceTableRowOutput("fact_extraction.extractor_unit", value: "cpu", table: table, now: now)
            Issue.record("a value the row does not take must be refused")
        } catch let error as ValidationError {
            #expect(error.message == "invalid value 'cpu' for 'fact_extraction.extractor_unit'; allowed: gpu, neural_engine")
        }
        await storage.close()
    }

    @Test("get, set and refuse a per-kind quality level")
    func qualityLevels() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("preference-levels-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        let table = EstatePreferenceTable(storage: storage)
        try await table.ensure()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        #expect(try await qualityLevelOutput("fact_extraction.level.age", value: nil, table: table, now: now) == "90")
        #expect(try await qualityLevelOutput("fact_extraction.level.age", value: "80", table: table, now: now)
                == "fact_extraction.level.age 80")
        #expect(try await qualityLevelOutput("fact_extraction.level.age", value: nil, table: table, now: now) == "80")
        for (key, value, message) in [("fact_extraction.level.age", "70", "invalid level '70' for fact kind 'age'; allowed: 95, 90, 85, 80, 75"),
                                      ("fact_extraction.level.not_a_kind", "90", "unknown fact kind 'not_a_kind'"),
                                      ("fact_extraction.level.", "90", "unknown fact kind ''")] {
            do {
                _ = try await qualityLevelOutput(key, value: value, table: table, now: now)
                Issue.record("\(key) \(value) must be refused")
            } catch let error as ValidationError {
                #expect(error.message == message)
            }
        }
        #expect(try await table.qualityLevelRows() == ["age": "80"])
        #expect(try await qualityLevelOutput("fact_extraction.judge", value: nil, table: table, now: now) == nil)
        await storage.close()
    }
}
