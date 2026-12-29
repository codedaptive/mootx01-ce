// UpgradePreferenceTableStepTests.swift
//
// The preference table upgrade step's other-estate import on fixture estates
// (never a live one): one run imports the shared `config.json`'s moved keys
// into every other registered estate once, a row cleared after that stays
// cleared, and an estate whose database is missing keeps the keys in the file.
// The step itself, run through the typed step wrapper, fails with the error of
// a catalog that does not read or of another estate that cannot take the keys,
// and keeps them in the file; the other-estate import throws on a config.json
// that does not read rather than reading it as nothing to move.
// The records and the settings directory are fixtures; nothing reads the
// product configuration directory.

import Foundation
import Synchronization
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
@testable import mootx01

@Suite("Upgrade preference table step")
struct UpgradePreferenceTableStepTests {

    private func estate(_ name: String, in root: URL, withDatabase: Bool,
                        stamp: EstateFormatVersion = .current) async throws -> EstateRecord {
        let record = EstateRecord(name: name, directory: root.appendingPathComponent(name), kind: .registered)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try EstateCatalog.writeManifest(EstateManifest(name: name, schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: .current, encryption: .plaintext, created: "2026-10-06T00:00:00Z"), to: record)
        if withDatabase {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
            try await EstateFormatStore(storage: storage).stamp(stamp, now: Date(timeIntervalSince1970: 1_790_000_000))
            try await EstatePreferenceTable(storage: storage).ensure()
            await storage.close()
        }
        return record
    }

    @Test("one run imports every registered estate once; the keys wait for a missing one")
    func importsEveryRegisteredEstateOnce() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-\(UUID().uuidString)")
        let settings = root.appendingPathComponent("config")
        try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        try Data(#"{"recall":{"effort":"medium"}}"#.utf8).write(to: settings.appendingPathComponent("config.json"))
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let beta = try await estate("beta", in: root, withDatabase: true)
        let missing = try await estate("missing", in: root, withDatabase: false)
        let records = [missing, alpha, beta]
        func effort(_ record: EstateRecord) async throws -> String? {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
            let value = try await EstatePreferenceTable(storage: storage).value(.recallEffort)
            await storage.close()
            return value
        }
        func clearEffort(_ record: EstateRecord) async throws {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
            try await EstatePreferenceTable(storage: storage).remove(.recallEffort)
            await storage.close()
        }
        let active = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: alpha.databaseURL, busyTimeout: 5.0)))
        let table = EstatePreferenceTable(storage: active)
        let admission = mintSchemaUpgradeAdmission()
        #expect(try await UpgradeCommand.importIntoOtherRegisteredEstates(besides: alpha, records: records,
                settingsDirectory: settings, table: table, admission: admission, now: now) == ["missing"])
        #expect(try await effort(beta) == "medium")
        try await clearEffort(beta)
        #expect(try await UpgradeCommand.importIntoOtherRegisteredEstates(besides: alpha, records: records,
                settingsDirectory: settings, table: table, admission: admission, now: now) == ["missing"])
        #expect(try await effort(beta) == nil)
        #expect(try await UpgradeCommand.importIntoOtherRegisteredEstates(besides: alpha, records: [alpha, beta],
                settingsDirectory: settings, table: table, admission: admission, now: now).isEmpty)
        let transient = EstateRecord(name: "t", directory: root.appendingPathComponent("t"), kind: .transient)
        #expect(try await UpgradeCommand.importIntoOtherRegisteredEstates(besides: transient, records: records,
                settingsDirectory: settings, table: table, admission: admission, now: now).isEmpty)
        await active.close()
    }

    /// The step folds the estate manifest's settings before the config.json
    /// import, inside the same storage open. The Swift step runs inside the
    /// launchd quiesce, so its order is checked in source and the fold itself on
    /// fixtures in GeniusLocusKit's EstateSettingTests.
    @Test("the preference step runs and prints the manifest fold before the config.json import")
    func stepFoldsBeforeImport() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Sources/mootx01/Commands/UpgradeCommand.swift")
        let source = try String(contentsOf: url, encoding: .utf8)
        let step = try #require(source.range(of: "private func runPreferenceTableMigration("))
        let fold = try #require(source.range(of: "ManifestPreferenceFold.run(", range: step.upperBound..<source.endIndex))
        let importStep = try #require(source.range(of: "PreferenceTableMigration.run(", range: step.upperBound..<source.endIndex))
        #expect(fold.lowerBound < importStep.lowerBound)
        // The fold's line prints before the import runs.
        let line = try #require(source.range(of: "print(Self.manifestFoldLine(", range: step.upperBound..<source.endIndex))
        #expect(fold.lowerBound < line.lowerBound && line.lowerBound < importStep.lowerBound)
    }

    /// The catalog read the step is given, refusing.
    private struct CatalogUnreadable: Error {}

    /// How a fixture sibling estate is made unable to take the moved keys.
    enum SiblingFault: CaseIterable, Sendable {
        /// Its estate.json is not JSON, so its open posture (its key) does not resolve.
        case manifestUnreadable
        /// Its database file is read-only, so the import's write fails.
        case databaseReadOnly
    }

    /// A shared settings directory under `root` whose config.json holds one
    /// moved preference, with the file's bytes.
    private func sharedSettings(in root: URL) throws -> (directory: URL, file: URL, bytes: Data) {
        let directory = root.appendingPathComponent("config")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let file = directory.appendingPathComponent("config.json")
        let bytes = Data(#"{"recall":{"effort":"medium"}}"#.utf8)
        try bytes.write(to: file)
        return (directory, file, bytes)
    }

    private func runStep(_ estate: EstateRecord, settings: URL,
                         records: @escaping @Sendable () throws -> [EstateRecord]) async -> UpgradeCommand.UpgradeFailure? {
        do {
            try await UpgradeCommand.runEstateSteps([.preferenceTableMigration]) { _ in
                try await UpgradeCommand.preferenceTableMigration(
                    estate: estate, encryption: .plaintext, settingsDirectory: settings,
                    catalogRecords: records, admission: mintSchemaUpgradeAdmission(),
                    now: Date(timeIntervalSince1970: 1_790_000_000))
            }
            return nil
        } catch let failure as UpgradeCommand.UpgradeFailure {
            return failure
        } catch {
            Issue.record("the step must fail typed, got \(error)")
            return nil
        }
    }

    /// The owner cause a preference-table-migration step failure carries, nil
    /// for any other step or a refusal.
    private func preferenceCause(_ failure: UpgradeCommand.UpgradeFailure?) -> (any Error)? {
        guard case let .estateStep(.preferenceTableMigration, .thrown(cause))? = failure else { return nil }
        return cause
    }

    @Test("a sibling estate that cannot take the moved keys fails the step with its own error, and config.json keeps them",
          arguments: SiblingFault.allCases)
    func siblingFailureFailsTheStep(_ fault: SiblingFault) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-fault-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = try sharedSettings(in: root)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let beta = try await estate("beta", in: root, withDatabase: true)
        switch fault {
        case .manifestUnreadable:
            try Data("{".utf8).write(to: beta.manifestURL)
        case .databaseReadOnly:
            // 0o444: read for everyone, write for nobody.
            try FileManager.default.setAttributes([.posixPermissions: 0o444], ofItemAtPath: beta.databaseURL.path)
        }
        let failure = await runStep(alpha, settings: settings.directory, records: { [alpha, beta] })
        let cause = preferenceCause(failure)
        #expect(cause != nil, "the sibling's failure must fail the preference step, got \(String(describing: failure))")
        if fault == .manifestUnreadable {
            #expect(cause is EstateOpenPosture.Error, "the cause is the sibling's posture error, got \(String(describing: cause))")
        }
        #expect(try Data(contentsOf: settings.file) == settings.bytes, "config.json must keep the moved keys")
    }

    @Test("an unreadable catalog fails the step with the catalog's error, and config.json keeps the moved keys")
    func unreadableCatalogFailsTheStep() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-catalog-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = try sharedSettings(in: root)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let failure = await runStep(alpha, settings: settings.directory, records: { throw CatalogUnreadable() })
        #expect(preferenceCause(failure) is CatalogUnreadable,
                "the catalog's error must fail the preference step, got \(String(describing: failure))")
        #expect(try Data(contentsOf: settings.file) == settings.bytes, "config.json must keep the moved keys")
    }

    @Test("an older sibling refuses the step with one upgrade line, and config.json keeps the moved keys")
    func olderSiblingRefusesTheStep() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-older-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = try sharedSettings(in: root)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let beta = try await estate("beta", in: root, withDatabase: true, stamp: .v1_0)
        let printed = Mutex("")
        let failure = await Mootx01Output.$writer.withValue(
            .init(standardOutput: { text in printed.withLock { $0 += text } }, standardError: { _ in })) {
            await runStep(alpha, settings: settings.directory, records: { [alpha, beta] })
        }
        let refusal = "estate beta needs upgrade: estate format 1.0 requires migration to \(EstateFormatVersion.current); "
            + "run mootx01 upgrade with the estate stopped; run mootx01 upgrade"
        #expect(failure?.description == "upgrade estate step preference-table-migration failed: \(refusal)")
        let lines = printed.withLock { $0 }.split(separator: "\n")
        #expect(lines.filter { $0.contains("needs upgrade") } == ["mootx01 upgrade: \(refusal)"])
        #expect(!lines.contains { $0.contains("preference table migration failed") })
        #expect(try Data(contentsOf: settings.file) == settings.bytes, "config.json must keep the moved keys")
    }

    @Test("a sibling with no database yet waits: the step succeeds and config.json keeps the moved keys")
    func missingSiblingWaits() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-wait-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = try sharedSettings(in: root)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let missing = try await estate("missing", in: root, withDatabase: false)
        let failure = await runStep(alpha, settings: settings.directory, records: { [alpha, missing] })
        #expect(failure == nil, "a sibling with no database is no work, got \(String(describing: failure))")
        #expect(try Data(contentsOf: settings.file) == settings.bytes, "config.json must keep the moved keys")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: alpha.databaseURL, busyTimeout: 5.0)))
        let effort = try await EstatePreferenceTable(storage: storage).value(.recallEffort)
        await storage.close()
        #expect(effort == "medium", "the active estate took the moved key")
    }

    @Test("an unreadable config.json fails the sibling import rather than reading as nothing to move")
    func unreadableSettingsFailTheSiblingImport() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-prefs-broken-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let settings = try sharedSettings(in: root)
        let broken = Data("{broken settings".utf8)
        try broken.write(to: settings.file)
        let alpha = try await estate("alpha", in: root, withDatabase: true)
        let beta = try await estate("beta", in: root, withDatabase: true)
        let active = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: alpha.databaseURL, busyTimeout: 5.0)))
        await #expect(throws: (any Error).self, "a moved-values read failure must not read as no keys to wait for") {
            _ = try await UpgradeCommand.importIntoOtherRegisteredEstates(
                besides: alpha, records: [alpha, beta], settingsDirectory: settings.directory,
                table: EstatePreferenceTable(storage: active), admission: mintSchemaUpgradeAdmission(),
                now: Date(timeIntervalSince1970: 1_790_000_000))
        }
        await active.close()
        #expect(try Data(contentsOf: settings.file) == broken)
    }

    @Test("the manifest fold's lines are the Rust step's")
    func foldLines() {
        #expect(UpgradeCommand.manifestFoldLine(.init(found: [], copied: []))
                == "  ✓ preference table: nothing to move from the estate manifest")
        #expect(UpgradeCommand.manifestFoldLine(.init(found: ["consolidation", "maintenance"], copied: ["consolidation"]))
                == "  ✓ preference table: 1 of 2 estate manifest setting(s) copied, all 2 removed from the manifest (consolidation, maintenance)")
    }
}
