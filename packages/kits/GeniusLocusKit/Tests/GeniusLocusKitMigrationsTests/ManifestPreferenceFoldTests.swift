import Foundation
import PersistenceKitSchemaMigrations
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport

private func exec(_ sql: String, at url: URL) throws {
    var db: OpaquePointer?
    let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    #expect(opened == SQLITE_OK)
    defer { sqlite3_close(db) }
    #expect(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK, "\(sql)")
}

@Suite("Estate settings — the upgrade's manifest fold on a fixture estate", .scratchDirectory)
struct ManifestPreferenceFoldTests {
    @Test("copies each value exactly except the fact extraction preference, keeps a table value, removes the moved manifest rows, and reruns as a no-op")
    func foldsOnce() async throws {
        let directory = TestScratch.directory.appendingPathComponent("meta-fold-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: directory.appendingPathComponent("estate.sqlite")))
        let old: [String: String] = [
            "fact_extraction": "off", "consolidation": "off", "contradiction_sweep": "on",
            "cross_encoder_routing": "off", "maintenance": "off", "adaptive_recall": "on",
            "fact_extractor": "apple", "chest_contradiction_candidates": "on", "chest_recall_diversity": "off",
            "fact_confidence_floor": "1e-05",
            "modes_config": #"{"coaching_calls":0,"sticky_enabled":false}"#,
            "feature_preference.fact-extraction": #"{"enabled" : false, "taskID":"fact-extraction"}"#,
            "feature_preference.lattice-score": #"{"enabled":true,"taskID":"lattice-score"}"#,
            "device_execution.phone.lattice-score": "{\"deviceID\":\"phone\",\n \"taskID\":\"lattice-score\"}",
        ]
        do {
            let storage = try SQLiteStorage(configuration: config)
            let estate = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "fold"), now: fixedNow)
            try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
            for (key, value) in old { try await estate.setMeta(key: key, value: value) }
            try await estate.setMeta(key: "lane_weights", value: #"{"bm25":1.5}"#)
            try await EstatePreferenceTable(storage: storage).setSetting("maintenance", to: "on", now: fixedNow)
            await storage.close()
        }
        let storage = try SQLiteStorage(configuration: config)
        let table = EstatePreferenceTable(storage: storage)
        let first = try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: laterNow)
        #expect(first.found == old.keys.sorted())
        let notCopied: Set = ["maintenance", "feature_preference.fact-extraction"]
        #expect(first.copied == old.keys.sorted().filter { !notCopied.contains($0) })
        for (key, value) in old where !notCopied.contains(key) {
            #expect(try await table.setting(key) == value, "\(key) copied exactly")
        }
        #expect(try await table.setting("feature_preference.fact-extraction") == nil, "never copied")
        #expect(try await table.setting("maintenance") == "on", "the table's own value is kept")
        #expect(try await stamp("maintenance", in: storage) == "2026-09-21T14:13:20Z")
        let manifest = try await ManifestRows.values(in: storage) { _ in true }
        for key in old.keys { #expect(manifest[key] == nil, "\(key) left the manifest") }
        #expect(manifest["lane_weights"] == #"{"bm25":1.5}"#, "a calibration key stays")
        #expect(manifest["estate_uuid"] != nil, "identity stays")

        let stampBefore = try await stamp("consolidation", in: storage)
        let second = try await ManifestPreferenceFold.run(
            storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: laterNow.addingTimeInterval(600))
        #expect(second == ManifestPreferenceFold.Report(found: [], copied: []))
        #expect(try await stamp("consolidation", in: storage) == stampBefore, "the second run writes nothing")
        await storage.close()
    }

    @Test("the fact extraction preference is removed from the manifest and never copied, whatever its value",
          arguments: [
              #"{"enabled":true,"taskID":"fact-extraction"}"#,
              #"{"enabled":false,"taskID":"fact-extraction"}"#,
          ])
    func foldSkipsFactExtractionPreference(value: String) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "fx"), now: fixedNow)
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        try await estate.setMeta(key: "feature_preference.fact-extraction", value: value)
        try await estate.setMeta(key: "consolidation", value: "off")
        let table = EstatePreferenceTable(storage: storage)

        let first = try await ManifestPreferenceFold.run(
            storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: laterNow)
        #expect(first == ManifestPreferenceFold.Report(
            found: ["consolidation", "feature_preference.fact-extraction"], copied: ["consolidation"]))
        #expect(try await table.setting("feature_preference.fact-extraction") == nil)
        #expect(try await table.setting("consolidation") == "off")
        let manifest = try await ManifestRows.values(in: storage) { _ in true }
        #expect(manifest["feature_preference.fact-extraction"] == nil)
        #expect(manifest["consolidation"] == nil)

        let second = try await ManifestPreferenceFold.run(
            storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: laterNow.addingTimeInterval(600))
        #expect(second == ManifestPreferenceFold.Report(found: [], copied: []))
        #expect(try await table.setting("feature_preference.fact-extraction") == nil)
        #expect(try await stamp("consolidation", in: storage) == "2026-09-21T14:23:20Z", "the second run writes nothing")
    }

    @Test("an estate with nothing to fold writes nothing, not even the table")
    func nothingToFold() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "empty"), now: fixedNow)
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        let table = EstatePreferenceTable(storage: storage)
        #expect(try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: fixedNow)
                == ManifestPreferenceFold.Report(found: [], copied: []))
        #expect(try await table.exists() == false)
    }

    private func fixture() async throws -> (URL, EstateConfiguration) {
        let directory = TestScratch.directory.appendingPathComponent("meta-fold-fail-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let url = directory.appendingPathComponent("estate.sqlite")
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        let storage = try SQLiteStorage(configuration: config)
        let estate = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "fail"), now: fixedReferenceTime)
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        try await estate.setMeta(key: "consolidation", value: "off")
        try await estate.setMeta(key: "fact_confidence_floor", value: "0.4")
        try await EstatePreferenceTable(storage: storage).ensure()
        await storage.close()
        return (url, config)
    }

    @Test("a failed table write leaves the manifest unchanged")
    func failedTableWriteKeepsManifest() async throws {
        let (url, config) = try await fixture()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        try exec("CREATE TRIGGER refuse_prefs BEFORE INSERT ON estate_preferences BEGIN SELECT RAISE(ABORT, 'refused'); END;", at: url)
        let storage = try SQLiteStorage(configuration: config)
        await #expect(throws: (any Error).self) {
            try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: EstatePreferenceTable(storage: storage), now: fixedNow)
        }
        let manifest = try await ManifestRows.values(in: storage, matching: EstateSettingKeys.contains)
        #expect(manifest == ["consolidation": "off", "fact_confidence_floor": "0.4"])
        await storage.close()
    }

    @Test("a failed manifest removal leaves every value in the table, and the rerun finishes")
    func failedRemovalKeepsTable() async throws {
        let (url, config) = try await fixture()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        try exec("CREATE TRIGGER refuse_meta BEFORE DELETE ON manifest BEGIN SELECT RAISE(ABORT, 'refused'); END;", at: url)
        var storage = try SQLiteStorage(configuration: config)
        await #expect(throws: (any Error).self) {
            try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: EstatePreferenceTable(storage: storage), now: fixedNow)
        }
        let table = EstatePreferenceTable(storage: storage)
        #expect(try await table.setting("consolidation") == "off")
        #expect(try await table.setting("fact_confidence_floor") == "0.4")
        await storage.close()
        try exec("DROP TRIGGER refuse_meta;", at: url)
        storage = try SQLiteStorage(configuration: config)
        let rerun = try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: EstatePreferenceTable(storage: storage), now: laterNow)
        #expect(rerun == ManifestPreferenceFold.Report(found: ["consolidation", "fact_confidence_floor"], copied: []))
        #expect(try await ManifestRows.values(in: storage, matching: EstateSettingKeys.contains).isEmpty)
        await storage.close()
    }

    @Test("a table row whose value does not read as text is kept, not written over")
    func unreadableRowIsHeld() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "blob"), now: fixedReferenceTime)
        try await EstateFormatStore(storage: storage).stamp(.current, now: fixedNow)
        try await estate.setMeta(key: "consolidation", value: "off")
        let table = EstatePreferenceTable(storage: storage)
        try await table.ensure()
        _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
            "key": .text("consolidation"), "value": .blob(Data([0x01, 0x02])), "updated_at": .text("2026-01-01T00:00:00Z")],
            conflictColumns: ["key"])
        let report = try await ManifestPreferenceFold.run(storage: storage, admission: mintSchemaUpgradeAdmission(), table: table, now: fixedNow)
        #expect(report == ManifestPreferenceFold.Report(found: ["consolidation"], copied: []))
        let rows = try await storage.rowStore.query(table: EstatePreferenceTable.tableName,
            where: .eq(Column(table: EstatePreferenceTable.tableName, name: "key"), .text("consolidation")))
        #expect(rows.first?.values["value"] == .blob(Data([0x01, 0x02])))
    }
}
