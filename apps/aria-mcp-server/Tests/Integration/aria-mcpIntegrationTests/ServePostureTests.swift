import Foundation
@_spi(Testing) import GeniusLocusKit
import Testing

@Suite("aria-mcp serve posture")
struct ServePostureTests: BinaryRunning {
    // A registered SQLite serve uses the real Keychain for its federation identity.
    // These transient cases exercise the plaintext and off storage configurations without it.
    @Test(arguments: [Optional<EstateManifest.Encryption>.none, .some(.off)])
    func transientSQLitePostureServes(declaration: EstateManifest.Encryption?) throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let directory = scratch.appendingPathComponent("est/x", isDirectory: true)
        let estate = EstateRecord(name: "x", directory: directory, kind: .transient)
        let configuration = FrozenCatalogOpenTests.configurationDirectory(in: scratch)
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        try EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            let catalog = try EstateCatalog.create()
            try #require(try catalog.registeredRecord(selecting: directory.path) == nil)
        }
        if let declaration {
            try EstateCatalog.writeManifest(
                EstateManifest(name: estate.name, schemaVersion: GeniusLocusKitSchema.version,
                               formatVersion: .current, encryption: declaration, created: "1970-01-01T00:00:00Z"),
                to: estate)
        }
        let run = try Self.runBinary(binary, arguments: ["--db", directory.path], scratch: scratch, timeout: 180)
        #expect(run.completed, "aria-mcp exceeded 180 seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 0, "stderr: \(run.stderr)")
        #expect(run.stderr.contains("ARIA_MCP starting (estate: x [transient]"), "stderr: \(run.stderr)")
        #expect(run.stderr.contains("ARIA_MCP exiting (stdin closed)"), "stderr: \(run.stderr)")
        let database = try Data(contentsOf: estate.databaseURL)
        #expect(!database.isEmpty)
        #expect(database.starts(with: Array("SQLite format 3\0".utf8)))
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("db.key").path))
        #expect(try EstateCatalog.readManifest(of: estate).encryption == .off)
    }
}
