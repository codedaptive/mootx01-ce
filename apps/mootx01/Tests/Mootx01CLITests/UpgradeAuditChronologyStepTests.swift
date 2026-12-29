// UpgradeAuditChronologyStepTests.swift
//
// The upgrade's routing and pre-schema audit repair. The tests consume PersistenceKit's
// checked-in historical fixture unchanged by copying it to a temporary directory.

#if os(macOS)
import CryptoKit
import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import LocusKitSchemaMigrations
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
@testable import mootx01

@Suite("Upgrade audit chronology repair step", .serialized)
struct UpgradeAuditChronologyStepTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000.123)

    private static func temporaryDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-audit-chronology-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    private static func withStorage(at url: URL, _ body: (SQLiteStorage) async throws -> Void) async throws {
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let storage = try SQLiteStorage(configuration: configuration)
        do {
            try await body(storage)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    private static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // Mootx01CLITests
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // mootx01
            .deletingLastPathComponent() // apps
            .deletingLastPathComponent() // repository root
            .appendingPathComponent("packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite")
    }

    private static func copyFixture(to directory: URL) throws -> URL {
        let copy = directory.appendingPathComponent("estate.sqlite")
        try FileManager.default.copyItem(at: fixtureURL, to: copy)
        return copy
    }

    @Test("the reserve-12 fixture is the historical populated no-ledger shape")
    func reserve12FixtureIsTheHistoricalNoLedgerShape() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-audit-chronology-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let copy = try Self.copyFixture(to: directory)
        let sourceBytes = try Data(contentsOf: Self.fixtureURL)
        let copyBytes = try Data(contentsOf: copy)
        #expect(sourceBytes.count == 28_672)
        #expect(sourceBytes.count > 20 && sourceBytes[20] == 12)
        #expect(SHA256.hash(data: sourceBytes).map { String(format: "%02x", $0) }.joined() ==
                "a150bd23ed8f7438b1ad509ed4eb7abe6f7a9359c8c3f9086b7fe4852770b686")
        #expect(copyBytes == sourceBytes)

        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: copy, busyTimeout: 5.0))
        let storage = try SQLiteStorage(configuration: configuration)
        do {
            #expect(try await storage.hasNoTables() == false)
            let stored = try await storage.currentSchemaVersion(for: LocusKitSchema.kitID)
            #expect(LocusKitSchema.upgradePath(storedVersion: stored) == .fresh)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    @Test("the reserve-12 fixture's two historical rows are repaired and both chronology indexes rebuilt")
    func reserve12FixtureRepairsTwoRowsAndRebuildsBothChronologyIndexes() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try await Self.withStorage(at: Self.copyFixture(to: directory)) { storage in
            let report = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now))
            #expect(report.rowsRepaired == 2)
            #expect(report.rebuiltIndexes == ["_storagekit_audit_chrono", "_storagekit_audit_row_chrono"])
        }
    }

    @Test("a repeated repair writes nothing")
    func repeatRepairWritesNothing() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try await Self.withStorage(at: Self.copyFixture(to: directory)) { storage in
            _ = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now))
            let report = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now))
            #expect(report.rowsRepaired == 0)
            #expect(report.rebuiltIndexes.isEmpty)
        }
    }

    @Test("the epoch instant is refused before any repair write")
    func epochNowIsRefusedBeforeAnyWrite() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try await Self.withStorage(at: Self.copyFixture(to: directory)) { storage in
            do {
                _ = try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                    storage: storage, admission: mintSchemaUpgradeAdmission(), now: Date(timeIntervalSince1970: 0))
                Issue.record("the epoch instant must be refused")
            } catch StorageError.invalidConfiguration {
                // The epoch sentinel is not a usable repair instant.
            } catch {
                Issue.record("expected invalidConfiguration, got \(error)")
            }
            let report = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now))
            #expect(report.rowsRepaired == 2)
        }
    }

    @Test("a tableless estate is fresh and is not repaired")
    func tablelessEstateIsFreshAndNotRepaired() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try await Self.withStorage(at: directory.appendingPathComponent("empty.sqlite")) { storage in
            #expect(try await storage.hasNoTables())
            let stored = try await storage.currentSchemaVersion(for: LocusKitSchema.kitID)
            #expect(LocusKitSchema.upgradePath(storedVersion: stored) == .fresh)
            let report = try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now)
            #expect(report == nil)
        }
    }

    @Test("a healthy estate needs no chronology repair")
    func healthyEstateRepairsNothing() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        try await Self.withStorage(at: url) { storage in
            let kit = GeniusLocusKit()
            let handle = try await kit.provision(
                newDatabase: newDatabase,
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-audit-chronology"),
                params: EstateProvisionParams(estateName: "upgrade-audit-chronology", kind: .glk,
                    zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                    syncMode: .none, lifetime: .ephemeral),
                embeddingModels: [.deterministic], now: testNow)
            try await kit.close(handle)
        }
        try await Self.withStorage(at: url) { storage in
            let report = try #require(try await UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(
                storage: storage, admission: mintSchemaUpgradeAdmission(), now: Self.now))
            #expect(report.rowsRepaired == 0)
            #expect(report.rebuiltIndexes.isEmpty)
        }
    }

    @Test("the routing predicate sends a full upgrade down the install routine and a transient or backfill-only run down the estate-only branch")
    func routingPredicateSendsEachModeToTheMatrixStep() {
        #expect(UpgradeCommand.runsInstallRoutine(backfillOnly: false, transient: false))
        #expect(!UpgradeCommand.runsInstallRoutine(backfillOnly: false, transient: true))
        #expect(!UpgradeCommand.runsInstallRoutine(backfillOnly: true, transient: false))
        #expect(!UpgradeCommand.runsInstallRoutine(backfillOnly: true, transient: true))
    }
}
#endif
