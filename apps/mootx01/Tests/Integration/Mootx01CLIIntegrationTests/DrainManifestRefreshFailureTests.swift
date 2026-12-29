// DrainManifestRefreshFailureTests.swift
//
// A manifest refresh failure must stop drain and close its estate. This is an
// integration test because it opens and closes a real SQLite estate on disk.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

@Suite("drain manifest refresh failure", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct DrainManifestRefreshFailureTests {
    @Test func drainClosesEstateWhenManifestRefreshFails() async throws {
        struct RefreshFailure: Error, CustomStringConvertible {
            let description: String
        }

        let root = try #require(CatalogScope.root)
        let selector = root.appendingPathComponent("drain-refresh-failure").path
        let record = try EstateCatalog.open(selecting: selector).active
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "drain-refresh-failure-tests"),
            params: EstateProvisionParams(
                estateName: "drain-refresh-failure", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: testNow)
        try await kit.close(handle)
        #expect(DrainCommand.walSidecars(in: record.directory).isEmpty)

        let cause = "injected manifest refresh failure"
        let stderr = CapturedText()
        let settled = CapturedText()
        await Mootx01Output.$writer.withValue(.init(
            standardOutput: { _ in }, standardError: { stderr.append($0) })) {
            do {
                try await DrainCommand.drain(
                    db: selector, settled: { _ in settled.append("called") },
                    refreshManifest: { _, _, _, _ in throw RefreshFailure(description: cause) })
                Issue.record("drain must fail when manifest refresh throws")
            } catch let code as ExitCode {
                #expect(code == .failure)
            } catch {
                Issue.record("expected ExitCode.failure, got \(error)")
            }
        }

        let fatalLine = "mootx01 drain fatal: estate migration/wiring failed: \(cause)"
        #expect(stderr.value.split(separator: "\n").contains(Substring(fatalLine)))
        #expect(!stderr.value.contains("duties settled"))
        #expect(settled.value.isEmpty)
        #expect(DrainCommand.walSidecars(in: record.directory).isEmpty)
    }
}
#endif
