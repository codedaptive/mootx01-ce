// The upgrade route fails closed on a foreign database and forwards its instant to the schema repair.
#if os(macOS)
import ArgumentParser
import CryptoKit
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("upgrade audit chronology real route", .serialized)
struct UpgradeAuditChronologyRouteTests {
    private static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // Mootx01CLITests
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // mootx01
            .deletingLastPathComponent() // apps
            .deletingLastPathComponent() // repository root
            .appendingPathComponent("packages/kits/VaultKit/Tests/VaultKitTests/Fixtures/mempalace/knowledge_graph.sqlite3")
    }

    private static var historicalFixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // Mootx01CLITests
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // mootx01
            .deletingLastPathComponent() // apps
            .deletingLastPathComponent() // repository root
            .appendingPathComponent("packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite")
    }

    private static func capture(_ body: () async throws -> Void, at url: URL) async throws
        -> (failure: UpgradeCommand.UpgradeFailure?, stdout: String) {
        let capture = await OutputRecording.capture(body)
        switch capture.result {
        case .success: return (nil, capture.stdout)
        case .failure(let failure as UpgradeCommand.UpgradeFailure): return (failure, capture.stdout)
        case .failure(let error): throw error
        }
    }

    @Test("the schema step forwards the command instant to the repair")
    func theSchemaStepForwardsTheCommandInstantToTheRepair() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-audit-instant-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let config = root.appendingPathComponent("config", isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("estates/historical", isDirectory: true)
        try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let previous = EstateCatalog.configurationDirectoryOverride
        EstateCatalog.configurationDirectoryOverride = config
        defer { EstateCatalog.configurationDirectoryOverride = previous }

        var catalog = try EstateCatalog.open()
        try catalog.register(name: "historical", directory: directory, backend: .sqlite)
        let record = EstateRecord(name: "historical", directory: directory, backend: .sqlite)
        try EstateCatalog.writeManifest(EstateManifest(name: record.name,
            schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .plaintext, created: "2026-10-26T00:00:00Z"), to: record)
        try FileManager.default.copyItem(at: Self.historicalFixtureURL, to: record.databaseURL)
        let command = try UpgradeCommand.parse(["--backfill-only", "--db", "historical"])
        let now = Date(timeIntervalSince1970: 1_700_000_000.123)
        try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
            do {
                try await command.performEstateStep(.schema, route: .estateOnly, estate: record,
                    home: home, provideKey: nil, now: Date(timeIntervalSince1970: 0))
                Issue.record("the schema step must refuse the epoch sentinel")
            } catch StorageError.invalidConfiguration(let reason) {
                #expect(reason.contains("epoch sentinel"))
            } catch {
                Issue.record("expected invalidConfiguration, got \(error)")
            }
            try await command.performEstateStep(.schema, route: .estateOnly, estate: record,
                home: home, provideKey: nil, now: now)
        }

        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        do {
            let report = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: now))
            #expect(report.rowsRepaired == 0, "the schema step must have repaired the historical rows")
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    @Test("a foreign populated estate fails closed before the matrix step")
    func foreignPopulatedEstateFailsClosedBeforeTheMatrixStep() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-audit-route-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let config = root.appendingPathComponent("config", isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("estates/foreign", isDirectory: true)
        try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let previous = EstateCatalog.configurationDirectoryOverride
        EstateCatalog.configurationDirectoryOverride = config
        defer { EstateCatalog.configurationDirectoryOverride = previous }

        var catalog = try EstateCatalog.open()
        try catalog.register(name: "foreign", directory: directory, backend: .sqlite)
        let record = EstateRecord(name: "foreign", directory: directory, backend: .sqlite)
        try EstateCatalog.writeManifest(EstateManifest(name: record.name,
            schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .plaintext, created: "2026-10-26T00:00:00Z"), to: record)
        let source = try Data(contentsOf: Self.fixtureURL)
        try #require(SHA256.hash(data: source).map { String(format: "%02x", $0) }.joined() ==
                     "81d2e4593cf5685571d38c33ead9277bc3771ec088f49efa1b1904d5147981ba")
        try FileManager.default.copyItem(at: Self.fixtureURL, to: record.databaseURL)
        #expect(try Data(contentsOf: record.databaseURL) == source)

        let command = try UpgradeCommand.parse(["--backfill-only", "--db", "foreign"])
        let outcome = try await Self.capture({
            try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                try await UpgradeCommand.$homeDirectoryOverride.withValue(home) {
                    try await command.run(provideKey: nil)
                }
            }
        }, at: root.appendingPathComponent("stdout.txt"))
        var failedAtSchema = false
        if case .estateStep(.schema, .thrown(let error))? = outcome.failure,
           case .invalidQuery? = error as? StorageError { failedAtSchema = true }
        #expect(failedAtSchema, "the missing audit table must fail the schema step: \(String(describing: outcome.failure))")
        #expect(outcome.stdout.contains("audit chronology repair refused"), "stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains("✓ matrix records prepared"), "stdout: \(outcome.stdout)")

        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        do {
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }
}
}
#endif
