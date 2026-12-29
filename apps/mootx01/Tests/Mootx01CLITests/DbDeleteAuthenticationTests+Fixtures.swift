// DbDeleteAuthenticationTests+Fixtures.swift
//
// The scratch catalog with its `victim` estate, the delete runner, the fixed estate
// UUID and the entry and provisioning helpers shared by the db delete
// authentication suite's files.

#if os(macOS)
import ArgumentParser
import AriaMCP
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootInstallerCore
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    /// A scratch catalog holding the default estate (active) and one other
    /// registered estate, `victim`, whose directory carries a manifest and a
    /// database file.
    struct Scratch {
        let root: URL
        let previousOverride: URL?
        var catalog: EstateCatalog
        let victim: EstateRecord

        init() throws {
            let root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-db-delete-auth-\(UUID().uuidString)", isDirectory: true)
            let previous = EstateCatalog.configurationDirectoryOverride
            // A struct has no deinit and tearDown() is reached only after this
            // initializer returns, so a failure below restores the override and
            // removes the scratch tree here.
            do {
                let configuration = root.appendingPathComponent("config", isDirectory: true)
                try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
                EstateCatalog.configurationDirectoryOverride = configuration

                var catalog = try EstateCatalog.create()
                let directory = root.appendingPathComponent("estates/victim", isDirectory: true)
                try catalog.register(name: "victim", directory: directory)
                let victim = try #require(catalog.record(named: "victim"))
                try FileManager.default.createDirectory(at: victim.directory, withIntermediateDirectories: true)
                try EstateCatalog.writeManifest(EstateManifest(name: "victim", schemaVersion: GeniusLocusKitSchema.version,
                    formatVersion: .current, encryption: .plaintext, created: "2026-10-14T00:00:00Z"), to: victim)
                try Data("estate-bytes".utf8).write(to: victim.databaseURL)
                self.root = root
                previousOverride = previous
                self.catalog = catalog
                self.victim = victim
            } catch {
                EstateCatalog.configurationDirectoryOverride = previous
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }

        /// Restore the previous configuration directory and remove the scratch tree.
        func tearDown() {
            EstateCatalog.configurationDirectoryOverride = previousOverride
            try? FileManager.default.removeItem(at: root)
        }

        /// The scratch catalog file, never the user's: guards every assertion
        /// that reads the persisted catalog.
        var catalogIsScratch: Bool { EstateCatalog.catalogURL.path.hasPrefix(root.path) }
    }

    /// Run the delete and report whether it failed with `ExitCode.failure`.
    func deleteFailsWithExitFailure(_ scratch: inout Scratch, yes: Bool,
                                            authority: StubAuthority,
                                            confirm: (EstateRecord) -> Bool) async throws -> Bool {
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: yes, authority: authority,
                                                    confirm: confirm, disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
            return false
        } catch let code as ExitCode {
            return code == ExitCode.failure
        }
    }

    /// The estate UUID the stubbed reader returns. Every test that is not about
    /// the identity key stubs both identity steps with it.
    static let estateID = UUID(uuidString: "5E1C0A7E-0000-4000-8000-00000000D1E7")!

    /// The sorted names of the entries in `url`, or none when it cannot be listed.
    static func entryNames(_ url: URL) -> [String] {
        ((try? FileManager.default.contentsOfDirectory(atPath: url.path)) ?? []).sorted()
    }

    /// Provision a real, plaintext estate at `record` through the shipped
    /// GeniusLocusKit path, and return its UUID. The database is `record.databaseURL`
    /// and the plaintext `estate.json` sits beside it. The identity is ephemeral,
    /// so the Keychain is never touched.
    static func provisionPlaintextEstate(_ record: EstateRecord) async throws -> UUID {
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: .current, encryption: .plaintext, created: "2026-10-14T00:00:00Z"), to: record)
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "db-delete-identity"),
            params: EstateProvisionParams(estateName: record.name, kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic],
            now: testNow)
        try await kit.close(handle)
        await storage.close()
        return handle.estateUUID
    }
}
#endif
