#if os(macOS)
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import mootx01

extension ReusedEstateAdoptionTests {
    @Test(arguments: ["renamed-ciphertext", "off-plaintext", "off-ciphertext"])
    func adoptRespectsRecordPosture(scenario: String) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.activate("beta")
        var catalog = try scratch.load()
        let renamed = scenario == "renamed-ciphertext"
        if renamed { try catalog.rename("alpha", to: "renamed") }
        let record = try #require(catalog.record(named: renamed ? "renamed" : "alpha"))
        try EstateCatalog.writeManifest(EstateManifest(
            name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: renamed ? .encrypted : .off, created: "2026-10-14T00:00:00Z"), to: record)
        if scenario.hasSuffix("ciphertext") {
            try Data("ciphertext fixture".utf8).write(to: record.databaseURL)
        } else {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5),
                encryptionConfig: .plaintext))
            try await storage.open(schema: SchemaDeclaration(kitID: "adoption-test", version: 1, tables: []))
            await storage.close()
        }
        let config = scratch.root.appendingPathComponent("reuse-config", isDirectory: true)
        let manager = config.appendingPathComponent("moot-mgr", isDirectory: true)
        let moved = scratch.root.appendingPathComponent("moved-manager", isDirectory: true)
        try FileManager.default.createDirectory(at: manager, withIntermediateDirectories: true)
        try Data("history".utf8).write(to: manager.appendingPathComponent("history"))
        let before = try scratch.catalogBytes()
        var failure: (any Error)?
        do {
            try await ReusedEstateAdoption.adopt(record: record, catalog: &catalog,
                                                configurationDirectory: config, using: { url in
                try FileManager.default.moveItem(at: url, to: moved)
            })
        } catch { failure = error }

        if scenario.hasSuffix("ciphertext") {
            let error = try #require(failure)
            let text = String(describing: error)
            if renamed {
                #expect(text.hasPrefix("cannot inspect reused estate \(record.databaseURL.path): "))
                #expect(text.contains("is encrypted but its key could not be loaded"))
                #expect(!text.contains("manifest refused"))
            } else {
                let path = record.databaseURL.path
                #expect(text == "cannot inspect reused estate \(path): the estate file at \(path) is encrypted, but its manifest declares off. Nothing was opened, created or written. Run mootx01 upgrade to record the estate's encrypted posture in its manifest.")
            }
            #expect(try scratch.catalogBytes() == before)
            #expect(catalog.active.name == "beta")
            #expect(try scratch.load().active.name == "beta")
            #expect(try Data(contentsOf: manager.appendingPathComponent("history")) == Data("history".utf8))
            #expect(!FileManager.default.fileExists(atPath: moved.path))
        } else {
            #expect(failure == nil)
            #expect(try scratch.load().active.name == "alpha")
            #expect(try Data(contentsOf: moved.appendingPathComponent("history")) == Data("history".utf8))
        }
        #expect(!FileManager.default.fileExists(atPath: record.directory.appendingPathComponent("db.key").path))
    }
}
#endif
