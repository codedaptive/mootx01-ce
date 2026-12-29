import Foundation
import GeniusLocusKit
import MootProductIdentity
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing

@Suite("Preference command estate provisioning")
struct PreferenceCommandTests {
    private func run(_ arguments: [String], estate: URL) throws -> String {
        let result = try runMootx01Binary(["preference"] + arguments + ["--db", estate.path])
        let text = result.stderr + result.stdout
        try #require(result.status == 0, "\(text)")
        return text
    }

    @Test func freshEstateHasManifestDatabaseAndPersistentPreference() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("preference-command-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("nested/scratch")
        #expect(try run(["set", "fact_extraction", "off"], estate: directory) == "fact_extraction off\n")
        #expect(try run(["get", "fact_extraction"], estate: directory) == "off\n")
        #expect(try Set(FileManager.default.contentsOfDirectory(atPath: directory.path))
            == Set(["estate.json", "estate.sqlite"]))
        let record = EstateRecord(name: "scratch", directory: directory, kind: .transient)
        let manifest = try EstateCatalog.readManifest(of: record)
        #expect(manifest.name == "scratch")
        #expect(manifest.schemaVersion == GeniusLocusKitSchema.version)
        #expect(manifest.formatVersion == .current)
        #expect(manifest.encryption == .plaintext)
        let originalManifest = try Data(contentsOf: record.manifestURL)

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        do {
            let format = EstateFormatStore(storage: storage)
            #expect(try await format.readIfPresent() == .current)
            try await format.stamp(.v1_8, now: Date(timeIntervalSince1970: 0))
            #expect(try run(["set", "consolidation", "off"], estate: directory) == "consolidation off\n")
            #expect(try await format.readIfPresent() == .v1_8)
            #expect(try Data(contentsOf: record.manifestURL) == originalManifest)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    @Test(arguments: [EstateRecordKind.transient, .registered])
    func offEstateCreationNoticeIsForRegisteredEstates(kind: EstateRecordKind) throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("preference-off-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let home = root.appendingPathComponent("home", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        let directory = kind == .transient
            ? root.appendingPathComponent("scratch")
            : MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: home)
                .appendingPathComponent("databases/default")
        let record = EstateRecord(name: directory.lastPathComponent, directory: directory, kind: kind)
        try EstateCatalog.writeManifest(EstateManifest(name: record.name,
            schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .off, created: "2026-10-26T00:00:00Z"), to: record)
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))

        var environment = ProcessInfo.processInfo.environment.filter { !$0.key.hasPrefix("MOOTX01_") }
        environment["HOME"] = home.path
        environment["CFFIXED_USER_HOME"] = home.path
        environment["XDG_DATA_HOME"] = root.appendingPathComponent("data").path
        let result = try runMootx01Binary(
            ["preference", "set", "fact_extraction", "off"] + (kind == .transient ? ["--db", directory.path] : []),
            environment: environment)
        #expect(result.status == 0)
        #expect(result.stderr == (kind == .transient
            ? "" : "mootx01 preference: created estate 'default' UNENCRYPTED at \(record.directory.path).\n"))
        #expect(result.stdout == "fact_extraction off\n")
        #expect(FileManager.default.fileExists(atPath: record.databaseURL.path))
        #expect(try EstateCatalog.readManifest(of: record).encryption == .off)
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("db.key").path))
    }
}
