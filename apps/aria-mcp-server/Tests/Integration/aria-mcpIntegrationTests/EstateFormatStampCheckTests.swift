import Testing
import Foundation
import PersistenceKit
import LocusKit
@testable import GeniusLocusKit
@testable import aria_mcp

@Suite("aria-mcp estate format stamp check")
struct EstateFormatStampCheckTests: BinaryRunning, EstateFormatFixtures {
    /// The current stamp passes the check, and the complete binary reopens an
    /// existing estate with semantic wiring and without a manifest refresh.
    @Test func currentStampComposesAndReturnsAHandle() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: EstateFormatVersion.current)

        let checked = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: url, encryption: .plaintext, frozen: false)
        await checked.storage.close()
        #expect(checked.newDatabase == nil)

        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let estateDirectory = directory.appendingPathComponent("current-estate", isDirectory: true)
        // Full startup reaches the createCurrentLayout/manifest branch and proves the reopen
        // serves with semantic wiring. A healthy full first startup, which provisions
        // the complete estate, has run past 60 s while other live-estate startups ran
        // beside it. The 180 s ceiling only bounds a broken startup; a passing run
        // waits on process exit only.
        let provision = try Self.runBinary(
            binary, arguments: ["--db", estateDirectory.path], scratch: directory, timeout: 180)
        try #require(provision.completed, "fresh fixture startup exceeded 180 seconds: \(provision.stderr)")
        try #require(provision.reason == .exit)
        try #require(provision.status == 0, "the complete current fixture must provision successfully: \(provision.stderr)")
        let manifestURL = estateDirectory.appendingPathComponent("estate.json")
        let manifest = try JSONDecoder().decode(EstateManifest.self, from: Data(contentsOf: manifestURL))
        try #require(manifest.formatVersion == .current)
        try FileManager.default.removeItem(at: manifestURL)
        try #require(!FileManager.default.fileExists(atPath: manifestURL.path))

        let reopen = try Self.runBinary(
            binary, arguments: ["--db", estateDirectory.path], scratch: directory, timeout: 180)
        #expect(reopen.completed, "current estate reopen exceeded 180 seconds: \(reopen.stderr)")
        #expect(reopen.reason == .exit)
        #expect(reopen.status == 0, "an existing current estate must serve until stdio EOF: \(reopen.stderr)")
        #expect(reopen.stderr.contains("ARIA_MCP recall lit:"), "reopen must complete semantic wiring: \(reopen.stderr)")
        #expect(!FileManager.default.fileExists(atPath: manifestURL.path),
                "opening an existing current SQLite estate must not recreate estate.json")
        #expect(!reopen.stderr.contains("ARIA_MCP: estate manifest refreshed"),
                "opening an existing current SQLite estate must not refresh its manifest: \(reopen.stderr)")
    }

    @Test func binaryRefusesAnOlderStampWithExitOneAndWritesNothing() async throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }

        let estateDirectory = scratch.appendingPathComponent("older-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
        let databaseURL = try await Self.makeEstate(in: estateDirectory, stamp: Self.older)
        let before = try Self.snapshot(in: estateDirectory)

        let run = try Self.runBinary(binary, arguments: ["--db", estateDirectory.path], scratch: scratch)

        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(databaseURL.path)\": estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped"
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        #expect(!run.stderr.contains("ARIA_MCP fatal:"), "stderr: \(run.stderr)")
        let after = try Self.snapshot(in: estateDirectory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    /// Both fresh SQLite shapes must reach the shipping stdio server, not just
    /// return an estate handle before semantic wiring checks the format stamp.
    /// EOF on stdin lets a successful startup exit without a transport wait.
    @Test(arguments: [false, true])
    func binaryStartupCreatesFreshSQLiteAtEOF(zeroLength: Bool) async throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estateDirectory = scratch.appendingPathComponent("fresh-estate", isDirectory: true)
        let databaseURL = estateDirectory.appendingPathComponent("estate.sqlite")
        if zeroLength {
            try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
            try #require(FileManager.default.createFile(atPath: databaseURL.path, contents: Data()))
        } else {
            try #require(!FileManager.default.fileExists(atPath: estateDirectory.path))
        }

        // First startup constructs the complete estate and encoder defaults.
        // The ceiling only bounds a broken startup: process exit ends the wait.
        let run = try Self.runBinary(
            binary, arguments: ["--db", estateDirectory.path], scratch: scratch, timeout: 180)

        #expect(run.completed, "aria-mcp exceeded 180 seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 0, "fresh estate (zeroLength=\(zeroLength)) must serve until stdio EOF: \(run.stderr)")
        #expect(run.stderr.contains("ARIA_MCP recall lit:"), "startup must complete semantic wiring: \(run.stderr)")
        #expect(!run.stderr.contains("ARIA_MCP fatal:"), "fresh startup must not be refused: \(run.stderr)")
        let refusal = String(describing: EstateFormatError.migrationRequired(current: .current, cause: .unstamped))
        #expect(!run.stderr.contains(refusal), "a new estate must not receive the typed format refusal: \(run.stderr)")
        #expect(try !Self.bytes(at: databaseURL).isEmpty, "successful creation must populate estate.sqlite")
        let manifestURL = estateDirectory.appendingPathComponent("estate.json")
        try #require(FileManager.default.fileExists(atPath: manifestURL.path),
                     "fresh provisioning (zeroLength=\(zeroLength)) must create estate.json")
        let manifest = try JSONDecoder().decode(EstateManifest.self, from: Data(contentsOf: manifestURL))
        #expect(manifest.fileVersion == EstateManifest.currentFileVersion)
        #expect(manifest.name == estateDirectory.lastPathComponent)
        #expect(manifest.schemaVersion == GeniusLocusKitSchema.version)
        #expect(manifest.formatVersion == .current)
        #expect(manifest.encryption == .off)
        #expect(run.stderr.contains("ARIA_MCP: estate manifest refreshed"),
                "fresh provisioning (zeroLength=\(zeroLength)) must report its manifest refresh: \(run.stderr)")

        let storage = try await AriaMCPMain.checkedSQLiteStorage(
            databaseURL: databaseURL, encryption: .plaintext, frozen: false).storage
        let stamp: EstateFormatVersion?
        do {
            stamp = try await EstateFormatStore(storage: storage).readIfPresent()
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        #expect(stamp == .current, "a fresh estate (zeroLength=\(zeroLength)) must be stamped current; found \(String(describing: stamp))")
    }
}
