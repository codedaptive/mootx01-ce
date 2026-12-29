// UpgradeEstateStepResultOwnerRefusalTests.swift
//
// A conversion step's failure reaches its caller as the owner's own error, not
// as a Bool. The fixture estate file here is not a SQLite database and carries
// no key, so `SQLiteStorage.init` refuses it with
// `StorageError.backendUnavailable` before any LocusKit step runs. The fact
// source re-grade repair and vault-class backfill must throw that same error.
// These tests exercise real fixture seams, without starting a daemon or
// reading source strings.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("Upgrade estate step result propagation: owner refusals")
struct UpgradeEstateStepResultOwnerRefusalTests {
    /// A fixture estate under a fresh temporary directory. Its database file is
    /// not a SQLite header, so the file classifier reads it as ciphertext. The
    /// configuration is the default plaintext encryption, so no key is
    /// configured and the storage refuses the file at open. Returns the
    /// configuration and the directory the caller removes.
    private static func refusedEstate() throws -> (configuration: EstateConfiguration, directory: URL) {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-estate-step-result-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("estate.db")
        try Data("ciphertext bytes, not a SQLite header".utf8).write(to: url)
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        return (configuration, dir)
    }

    @Test("dense eligibility treats an absent basis table as no work, not a failed read")
    func denseEligibilityDistinguishesAbsentFromUnreadable() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-dense-probe-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.db"), busyTimeout: 5.0)))
        do {
            #expect(try await UpgradeCommand.staleFormatBasisProviders(storage: storage).isEmpty)
            // A physical basis table with a refused shape is not an absent table.
            // Its owner query error must reach the route rather than become no-work.
            try await storage.open(schema: SchemaDeclaration(kitID: "dense-probe-fixture", version: 1,
                tables: [TableDeclaration(name: "corpus_provider_basis",
                    columns: [.text("id", nullable: false)], primaryKey: ["id"])]))
            await #expect(throws: (any Error).self) {
                _ = try await UpgradeCommand.staleFormatBasisProviders(storage: storage)
            }
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    @Test("the fact source re-grade repair throws the owner's refusal to open the estate, rather than returning false")
    func factSourceRepairThrowsTheOwnersRefusal() async throws {
        let (configuration, dir) = try Self.refusedEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        let thrown = await #expect(throws: StorageError.self, "a refused estate must fail the fact source re-grade repair") {
            _ = try await UpgradeCommand.factSourceRegradeRepair(configuration: configuration,
                                                                 admission: mintSchemaUpgradeAdmission(),
                                                                 now: Date(timeIntervalSince1970: 1_800_000_000))
        }
        guard case .backendUnavailable(let reason)? = thrown else {
            Issue.record("the owner's backendUnavailable must reach the caller; got \(String(describing: thrown))")
            return
        }
        #expect(reason.contains("not a plaintext SQLite file"), "the owner's own reason, carried unchanged")
    }

    @Test("the vault-class backfill throws the owner's refusal to open the estate, rather than returning false")
    func vaultBackfillThrowsTheOwnersRefusal() async throws {
        let (configuration, dir) = try Self.refusedEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        let thrown = await #expect(throws: StorageError.self, "a refused estate must fail the vault-class backfill") {
            _ = try await UpgradeCommand.vaultClassBackfill(configuration: configuration)
        }
        guard case .backendUnavailable(let reason)? = thrown else {
            Issue.record("the owner's backendUnavailable must reach the caller; got \(String(describing: thrown))")
            return
        }
        #expect(reason.contains("not a plaintext SQLite file"), "the owner's own reason, carried unchanged")
    }
}
}
