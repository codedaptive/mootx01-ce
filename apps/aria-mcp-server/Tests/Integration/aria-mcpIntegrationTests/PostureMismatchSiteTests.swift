import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Testing

@Suite("aria-mcp posture mismatch")
struct PostureMismatchSiteTests: BinaryRunning, EstateFormatFixtures {
    @Test func registeredEncryptedDeclarationOnPlaintextEstateIsRefusedWithoutWrites() async throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let directory = scratch.appendingPathComponent("posture-estate", isDirectory: true)
        let configuration = FrozenCatalogOpenTests.configurationDirectory(in: scratch)
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        let estate = try EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "posture-estate", directory: directory)
            return try #require(try catalog.registeredRecord(selecting: directory.path))
        }
        try #require(estate.kind == .registered)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false)
        _ = try await Self.makeEstate(in: directory, stamp: .current)
        let manifest = EstateManifest(
            name: estate.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .encrypted, created: "1970-01-01T00:00:00Z")
        try EstateCatalog.writeManifest(manifest, to: estate)
        try #require(try Data(contentsOf: estate.databaseURL).starts(with: Array("SQLite format 3\0".utf8)))
        let before = try directoryContents(directory)

        let run = try Self.runBinary(binary, arguments: ["--db", directory.path], scratch: scratch, timeout: 180)

        #expect(run.completed, "aria-mcp exceeded its startup ceiling: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(estate.databaseURL.path)\": "
            + EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile.description
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        let after = try directoryContents(directory)
        #expect(after == before, "estate files or manifest changed; stderr: \(run.stderr)")
    }

    @Test func transientEncryptedDeclarationOnAbsentEstateIsRefusedWithoutWrites() throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let directory = scratch.appendingPathComponent("transient-estate", isDirectory: true)
        let configuration = FrozenCatalogOpenTests.configurationDirectory(in: scratch)
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        try EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            let catalog = try EstateCatalog.create()
            try #require(try catalog.registeredRecord(selecting: directory.path) == nil)
        }
        let estate = EstateRecord(name: "transient-estate", directory: directory, kind: .transient)
        let manifest = EstateManifest(
            name: estate.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: .encrypted, created: "1970-01-01T00:00:00Z")
        try EstateCatalog.writeManifest(manifest, to: estate)
        try #require(!FileManager.default.fileExists(atPath: estate.databaseURL.path))
        let before = try directoryContents(directory)

        let run = try Self.runBinary(binary, arguments: ["--db", directory.path], scratch: scratch, timeout: 180)

        #expect(run.completed, "aria-mcp exceeded its startup ceiling: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(estate.databaseURL.path)\": "
            + EstateOpenPosture.PostureMismatch.encryptedDeclaredOnTransientEstate.description
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        for suffix in ["", "-wal", "-journal"] {
            #expect(!FileManager.default.fileExists(atPath: estate.databaseURL.path + suffix))
        }
        let after = try directoryContents(directory)
        #expect(after == before, "estate files or manifest changed; stderr: \(run.stderr)")
    }

    private func directoryContents(_ directory: URL) throws -> [String: Data] {
        try Dictionary(uniqueKeysWithValues: FileManager.default.contentsOfDirectory(atPath: directory.path).map {
            ($0, try Data(contentsOf: directory.appendingPathComponent($0)))
        })
    }
}
