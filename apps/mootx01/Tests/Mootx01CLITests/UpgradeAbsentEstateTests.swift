// The real, install-free entry runs against scratch registered records. Nesting
// serializes the process-wide catalog redirect with all other CLI fixtures.
//
// The fixtures are in UpgradeAbsentEstateTests+Fixtures.swift, +Run.swift and
// +FloorFacts.swift; the declaration-repair gates, the schema refusal and the
// floor-mark twin in the +DeclarationRepair, +SchemaRefusal and +FloorMark files.
#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("upgrade absent estate real entry", .serialized)
struct UpgradeAbsentEstateTests {
    /// Real upgrade must obtain custody even with HARNESS-KEYFILE defeated by no db.key.
    @Test func upgradeAbsentEncryptedEntryThenFirstOpenIsCiphertext() async throws {
        let scratch = try Scratch(posture: .encrypted)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let keyURL = scratch.record.directory.appendingPathComponent("db.key")
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
        #expect(!FileManager.default.fileExists(atPath: keyURL.path))
        let provider = Provider()
        try await Self.run(provider)
        try #require(provider.calls.count == 1, "upgrade must provide the registered key, not infer plaintext from absence")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
        #expect(!FileManager.default.fileExists(atPath: keyURL.path))
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)

        // First open uses the exact bytes upgrade obtained, through the same
        // SQLiteStorage/EstateConfiguration surface as the grant-wire fixture.
        try await Self.firstOpen(scratch.record, encryption: .fullDatabase(key: provider.key))
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .ciphertext)
        #expect(!FileManager.default.fileExists(atPath: keyURL.path))
    }

    /// The parameterless `run()` must forward the key custody it is given: an encrypted
    /// registered estate reaches the provider through the real production entry.
    @Test func parameterlessRunForwardsKeyCustodyToTheExecutionBody() async throws {
        let scratch = try Scratch(posture: .encrypted)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let provider = Provider()
        try await Self.runProductionEntry(provider)
        try #require(provider.calls.count == 1, "run() must pass its key provider on, not nil")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }

    /// An invalid scheme is refused by PostgreSQLPool's parser before any socket.
    @Test(arguments: [false, true])
    func upgradeAbsentPostgreSQLEntryKeepsPostureAndNeverProvidesKey(missingManifest: Bool) async throws {
        let scratch = try Scratch(posture: .plaintext,
            backend: .postgresql(connectionString: "not-postgres://unused/estate"))
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let before = try Data(contentsOf: scratch.record.manifestURL)
        if missingManifest { try FileManager.default.removeItem(at: scratch.record.manifestURL) }
        let provider = Provider()
        do {
            try await Self.run(provider)
            Issue.record("invalid PostgreSQL scheme must fail the real upgrade entry")
        } catch is UpgradeCommand.UpgradeFailure {
            // The refusal is a typed estate step failure; the CLI boundary exits non-zero on it.
        }
        #expect(provider.calls.isEmpty, "a non-file record must never ask for a registered SQLite key")
        if !missingManifest { #expect(try Data(contentsOf: scratch.record.manifestURL) == before) }
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .plaintext)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }
}
}
#endif
