import Foundation
import PersistenceKitSchemaMigrations
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport

private func fixture(_ text: String) throws -> URL {
    let dir = FileManager.default.temporaryDirectory.appendingPathComponent("pref-migration-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    try Data(text.utf8).write(to: dir.appendingPathComponent("config.json"))
    return dir
}

private func freshTable() async throws -> EstatePreferenceTable {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
    return EstatePreferenceTable(storage: storage)
}

private func configObject(_ dir: URL) throws -> [String: Any] {
    try JSONSerialization.jsonObject(with: Data(contentsOf: dir.appendingPathComponent("config.json"))) as! [String: Any]
}

private let fullConfig = #"{"daemon":{"stats_store":"/kept"},"encoder":{"compute_unit":"gpu"},"fact_extraction":{"judge":"on","judge_package":"/pkg/judge","selector_package":"/pkg/sel","threshold_mode":"curves"},"recall":{"candidate_pick":"legacy","effort":"high"}}"#

@Suite("Preference table migration")
struct PreferenceTableMigrationTests {

    @Test("every moved value is copied exactly, then the keys leave config.json; a rerun is a no-op")
    func moves() async throws {
        let dir = try fixture(fullConfig)
        defer { try? FileManager.default.removeItem(at: dir) }
        let table = try await freshTable()
        let report = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                            mayRemoveFromSettings: { true })
        let all: [EstatePreferenceRow] = [.recallEffort, .recallCandidatePick, .factJudge, .factThresholdMode]
        #expect(report == .init(found: all, copied: all, removedFromSettings: true))
        #expect(try await table.values() == [.recallEffort: "high", .recallCandidatePick: "legacy",
                                             .factJudge: "on", .factThresholdMode: "curves"])
        let config = try configObject(dir)
        #expect(config["recall"] == nil, "an emptied section is removed")
        #expect((config["fact_extraction"] as? [String: String]) == ["judge_package": "/pkg/judge", "selector_package": "/pkg/sel"])
        #expect((config["daemon"] as? [String: String]) == ["stats_store": "/kept"])
        #expect((config["encoder"] as? [String: String]) == ["compute_unit": "gpu"])

        let before = try Data(contentsOf: dir.appendingPathComponent("config.json"))
        let again = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                           mayRemoveFromSettings: { Issue.record("nothing to remove"); return true })
        #expect(again == .init(found: [], copied: [], removedFromSettings: false))
        #expect(try Data(contentsOf: dir.appendingPathComponent("config.json")) == before)
        #expect(try await table.values().count == 4)
    }

    @Test("while another estate still reads the file the keys stay; a rerun copies nothing more")
    func sharedFileKeepsKeys() async throws {
        let dir = try fixture(fullConfig)
        defer { try? FileManager.default.removeItem(at: dir) }
        let table = try await freshTable()
        let first = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                           mayRemoveFromSettings: { false })
        #expect(first.copied.count == 4 && !first.removedFromSettings)
        #expect(try Data(contentsOf: dir.appendingPathComponent("config.json")) == Data(fullConfig.utf8))
        let second = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                            mayRemoveFromSettings: { false })
        #expect(second.found.count == 4 && second.copied.isEmpty && !second.removedFromSettings)
    }

    @Test("a row the table already holds is kept, never overwritten")
    func heldRowKept() async throws {
        let dir = try fixture(#"{"recall":{"effort":"high","candidate_pick":"legacy"}}"#)
        defer { try? FileManager.default.removeItem(at: dir) }
        let table = try await freshTable()
        try await table.set(.recallEffort, to: "ultra", now: fixedNow)
        let report = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                            mayRemoveFromSettings: { true })
        #expect(report.copied == [.recallCandidatePick])
        #expect(try await table.value(.recallEffort) == "ultra")
        #expect(try await table.value(.recallCandidatePick) == "legacy")
    }

    @Test("the import runs once: a row cleared after it stays cleared, and a marked estate takes nothing")
    func importsOnce() async throws {
        let dir = try fixture(fullConfig)
        defer { try? FileManager.default.removeItem(at: dir) }
        let table = try await freshTable()
        #expect(try await !table.settingsImported())
        _ = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                   mayRemoveFromSettings: { false })
        #expect(try await table.settingsImported())
        try await table.remove(.factJudge)
        let again = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                           mayRemoveFromSettings: { false })
        #expect(again.copied.isEmpty)
        #expect(try await table.value(.factJudge) == nil)
        let born = try await freshTable()
        try await born.markSettingsImported(now: fixedNow)
        #expect(try await PreferenceTableMigration.run(settingsDirectory: dir, table: born, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                       mayRemoveFromSettings: { false }).copied.isEmpty)
        #expect(try await born.values().isEmpty)
    }

    @Test("a file the readers refuse refuses the step and changes nothing")
    func refusals() async throws {
        for (text, error) in [
            (#"{"recall":{"effort":"low","effort":"high"}}"#, PreferenceTableMigrationError.repeatsAKey),
            ("[]", .notAnObject),
            (#"{"recall":{"effort":"low"},}"#, .notAnObject),
            (#"{"recall":"high"}"#, .sectionNotAnObject("recall")),
            (#"{"fact_extraction":{"judge":true}}"#, .notAString("fact_extraction.judge")),
        ] {
            let dir = try fixture(text)
            defer { try? FileManager.default.removeItem(at: dir) }
            let table = try await freshTable()
            await #expect(throws: error) {
                _ = try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                           mayRemoveFromSettings: { true })
            }
            #expect(try await table.exists() == false, "\(text)")
            #expect(try Data(contentsOf: dir.appendingPathComponent("config.json")) == Data(text.utf8), "\(text)")
        }
        #expect(PreferenceTableMigrationError.repeatsAKey.description == "config.json repeats a key")
        #expect(PreferenceTableMigrationError.notAString("recall.effort").description == "config.json recall.effort is not a string")
    }

    @Test("no file, or a file with none of the moved keys, moves nothing")
    func nothingToMove() async throws {
        let empty = FileManager.default.temporaryDirectory.appendingPathComponent("pref-migration-none-\(UUID().uuidString)")
        let table = try await freshTable()
        #expect(try await PreferenceTableMigration.run(settingsDirectory: empty, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                       mayRemoveFromSettings: { true }) == .init(found: [], copied: [], removedFromSettings: false))
        let dir = try fixture(#"{"daemon":{"stats_store":"/kept"}}"#)
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(try await PreferenceTableMigration.run(settingsDirectory: dir, table: table, admission: mintSchemaUpgradeAdmission(), now: fixedNow,
                                                       mayRemoveFromSettings: { true }).found.isEmpty)
        #expect(try await table.exists(), "the step creates the table even with nothing to move")
    }
}
