// PreEncryptionOrphanTests.swift
//
// CLI refusal framing and exit codes for an interrupted encryption. The
// source estate is provisioned with an ephemeral identity, then its closed
// SQLite file is moved to the pre-encryption aside. Commands select it by
// path, so even a missed refusal cannot use registered-estate key custody.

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

@Suite("CLI pre-encryption orphan refusals", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct PreEncryptionOrphanTests {
    /// Provision and close a scratch estate before modelling the interrupted swap.
    private static func plantOrphan(in scratch: MultiEstateMountScratch) async throws -> EstateRecord {
        let record = try EstateCatalog.open(selecting: scratch.selector("orphan")).active
        try #require(record.kind == .transient)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL), encryptionConfig: .plaintext))
        let kit = GeniusLocusKit()
        do {
            let handle = try await kit.provision(
                newDatabase: newDatabase,
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "pre-encryption-orphan-tests"),
                params: EstateProvisionParams(
                    estateName: record.name, kind: .locusOnly,
                    zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                    syncMode: .none, lifetime: .ephemeral),
                embeddingModels: [.deterministic],
                now: testNow)
            try await kit.close(handle)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        try EstateCatalog.writeManifest(
            EstateManifest(name: record.name, schemaVersion: GeniusLocusKitSchema.version,
                           formatVersion: .current, encryption: .plaintext,
                           created: "2026-10-14T00:00:00Z"), to: record)
        try FileManager.default.moveItem(
            at: record.databaseURL, to: URL(fileURLWithPath: record.databaseURL.path + ".pre-encryption"))
        try #require(!FileManager.default.fileExists(atPath: record.databaseURL.path))
        return record
    }

    /// Snapshot the closed fixture's estate files, including its manifest and aside.
    private static func snapshot(_ record: EstateRecord) throws -> [String: Data] {
        try Dictionary(uniqueKeysWithValues:
            FileManager.default.contentsOfDirectory(atPath: record.directory.path).map { name in
                (name, try Data(contentsOf: record.directory.appendingPathComponent(name)))
            })
    }

    /// Literal recovery text, independent of the error's formatter.
    private static func refusal(_ record: EstateRecord) -> String {
        let recovery = record.databaseURL.path + ".pre-encryption"
        return "the estate file is missing and \(recovery) holds the estate as it "
            + "was before encryption. MOOTx01 will not create a new estate in its "
            + "place. Nothing was written. Rename \(recovery) back to the estate's "
            + "own name, without the .pre-encryption suffix, then start again."
    }

    @Test("serve refuses a pre-encryption orphan with exit 1 and the recovery line, without changing its files")
    func preEncryptionOrphanRefusesServe() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try await Self.plantOrphan(in: scratch)
        let before = try Self.snapshot(record)
        let catalogBefore = try scratch.catalogBytes()

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "auto", "--db", record.directory.path], in: scratch)

        #expect(!run.timedOut, "the orphan refusal must finish before starting a resident")
        #expect(run.exit == 1)
        #expect(run.stdout.isEmpty)
        #expect(run.stderr == "mootx01 serve fatal: estate encryption posture unavailable: " + Self.refusal(record) + "\n")
        #expect(try Self.snapshot(record) == before)
        #expect(try scratch.catalogBytes() == catalogBefore)
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
        #expect(!FileManager.default.fileExists(atPath: record.pidURL.path))
    }

    @Test("preference and facts refuse a pre-encryption orphan with exit 1 and the recovery text, without changing its files")
    func preEncryptionOrphanRefusesPreferenceAndFacts() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try await Self.plantOrphan(in: scratch)
        let before = try Self.snapshot(record)
        let catalogBefore = try scratch.catalogBytes()
        let commands: [any AsyncParsableCommand] = [
            try PreferenceListCommand.parse(["--db", record.directory.path]),
            try FactsFloorCommand.parse(["--db", record.directory.path]),
        ]

        for var command in commands {
            let thrown = await #expect(throws: EstateOpenPosture.Error.self) {
                try await command.run()
            }
            let failure = try #require(thrown)
            #expect(Mootx01.exitCode(for: failure).rawValue == 1)
            #expect(Mootx01.message(for: failure) == Self.refusal(record))
            #expect(Mootx01.fullMessage(for: failure) == "Error: " + Self.refusal(record))
            #expect(try Self.snapshot(record) == before)
            #expect(try scratch.catalogBytes() == catalogBefore)
            #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
            #expect(!FileManager.default.fileExists(atPath: record.pidURL.path))
        }
    }
}
#endif
