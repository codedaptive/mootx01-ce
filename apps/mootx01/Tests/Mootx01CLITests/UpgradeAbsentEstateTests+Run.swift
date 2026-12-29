// UpgradeAbsentEstateTests+Run.swift
//
// The real estate-only entry runners (with and without stdout capture), the first
// open, the raw fixture SQL and the model packages line shared by the upgrade
// absent estate suite's files.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// Run only the real estate-only entry: no install or re-exec path is reached.
    static func run(_ provider: Provider) async throws {
        let command = try UpgradeCommand.parse(["--backfill-only", "--db", "absent"])
        try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
            try await command.run(provideKey: provider.provide)
        }
    }

    /// The estate step a typed upgrade failure names, or nil for any other error or none.
    static func failedStep(_ error: (any Error)?) -> UpgradeCommand.EstateStep? {
        guard case let .estateStep(step, _)? = error as? UpgradeCommand.UpgradeFailure else { return nil }
        return step
    }

    static func runCapturingStdout(_ provider: Provider) async throws
        -> (thrown: UpgradeCommand.UpgradeFailure?, stdout: String) {
        let capture = await OutputRecording.capture { try await Self.run(provider) }
        switch capture.result {
        case .success: return (nil, capture.stdout)
        case .failure(let failure as UpgradeCommand.UpgradeFailure): return (failure, capture.stdout)
        case .failure(let error): throw error
        }
    }

    /// Create the estate database at the record's path under `encryption`, through the same
    /// SQLiteStorage and kit surface as a first open, and close it again.
    static func firstOpen(_ record: EstateRecord, encryption: EstateEncryptionConfig) async throws {
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0),
            encryptionConfig: encryption))
        let kit = GeniusLocusKit()
        do {
            let handle = try await kit.provision(
                newDatabase: newDatabase,
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-absent"),
                params: EstateProvisionParams(estateName: "upgrade-absent", kind: .locusOnly,
                    zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                    syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: testNow)
            try await kit.close(handle)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    /// The parameterless `run()` entry, with `keyProvider` bound to the stub, so the stub is
    /// reached only if `run()` forwards the task-local custody to the execution body.
    static func runProductionEntry(_ provider: Provider) async throws {
        let command = try UpgradeCommand.parse(["--backfill-only", "--db", "absent"])
        try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
            try await UpgradeCommand.$keyProvider.withValue({ try provider.provide($0) }) {
                try await command.run()
            }
        }
    }

    /// The model package step's line with no models manifest shipped (`requireNoModelsManifest`).
    /// It is the second-last step of the estate-only route and prints on every run that reaches
    /// it, so its absence shows the route stopped before it.
    static let modelPackagesLine = "  ✓ model packages: no models manifest"

    /// Open through PersistenceKit's init-once entry, then run fixture SQL through the C API
    /// so the ledger can hold a row no kit surface writes. Initialization refusal propagates.
    static func execute(_ sql: String, at url: URL) throws {
        var connection: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &connection, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer { sqlite3_close_v2(connection) }
        guard opened == SQLITE_OK else { throw CocoaError(.fileWriteUnknown) }
        var message: UnsafeMutablePointer<CChar>?
        let code = sqlite3_exec(connection, sql, nil, nil, &message)
        defer { sqlite3_free(message) }
        guard code == SQLITE_OK else {
            Issue.record("fixture SQL failed: \(message.map { String(cString: $0) } ?? "code \(code)")")
            throw CocoaError(.fileWriteUnknown)
        }
    }
}
#endif
