// A frozen resident refuses before opening its estate and leaves the home unchanged.
// Integration group: this spawns the real daemon against a real estate.
#if os(macOS)
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import MootCommunityDaemon

@Suite("Community resident frozen refusal")
struct CommunityResidentFrozenRefusalTests {
    @Test func frozenResidentRefusesWithoutWriting() async throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("frozen-resident-\(UUID().uuidString)")
        let home = root.appendingPathComponent("home", isDirectory: true)
        try fm.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let config = home.appendingPathComponent("Library/Application Support/com.mootx01.ce", isDirectory: true)
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(config) {
            let catalog = try EstateCatalog.create()
            let registered = catalog.active
            try fm.createDirectory(at: registered.directory, withIntermediateDirectories: true)
            try EstateCatalog.writeManifest(
                EstateManifest(name: registered.name, schemaVersion: GeniusLocusKitSchema.version,
                               formatVersion: .current, encryption: .plaintext, created: "2026-10-14T00:00:00Z"),
                to: registered)
            try Data("{}".utf8).write(to: config.appendingPathComponent("config.json"))
            let host = CommunityEstateHost(
                record: EstateRecord(name: registered.name, directory: registered.directory, kind: .transient),
                kit: GeniusLocusKit(), ownerIdentifier: "frozen-refusal-test")
            _ = try await host.openEstate()
            try await host.closeEstate()
            try #require(fm.fileExists(atPath: registered.databaseURL.path), "fixture must contain a real database")
        }

        let binary = Bundle(for: FrozenRefusalBundleMarker.self).bundleURL.deletingLastPathComponent()
            .appendingPathComponent("mootx01-daemon")
        try #require(fm.isExecutableFile(atPath: binary.path), "built mootx01-daemon missing at \(binary.path)")
        let stdoutURL = root.appendingPathComponent("stdout")
        let stderrURL = root.appendingPathComponent("stderr")
        try Data().write(to: stdoutURL)
        try Data().write(to: stderrURL)
        let stdout = try FileHandle(forWritingTo: stdoutURL)
        let stderr = try FileHandle(forWritingTo: stderrURL)
        defer { try? stdout.close(); try? stderr.close() }
        let before = try frozenTree(home)
        let child = Process()
        child.executableURL = binary
        child.arguments = ["resident"]
        child.environment = ["HOME": home.path, "CFFIXED_USER_HOME": home.path,
                             "MOOTX01_FROZEN": "1", "PATH": "/usr/bin:/bin"]
        child.standardInput = FileHandle.nullDevice
        child.standardOutput = stdout
        child.standardError = stderr
        try child.run()
        let deadline = ContinuousClock.now.advanced(by: .seconds(60))
        while child.isRunning && ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(50))
        }
        let timedOut = child.isRunning
        if timedOut { kill(child.processIdentifier, SIGKILL) }
        child.waitUntilExit()
        let after = try frozenTree(home)
        let output = try String(contentsOf: stdoutURL, encoding: .utf8)
        let diagnostics = try String(contentsOf: stderrURL, encoding: .utf8)
        let refusal = "mootx01-daemon resident fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio."
        #expect(!timedOut, "resident hung: no exit within sixty seconds")
        #expect(child.terminationStatus == 1)
        #expect(diagnostics == refusal + "\n")
        #expect(output.hasSuffix("\n") && output.filter { $0 == "\n" }.count == 1)
        let report = (try? JSONSerialization.jsonObject(with: Data(output.utf8))) as? [String: String]
        #expect(report?["mode"] == "resident")
        #expect(report?["outcome"] == "startup-failed")
        #expect(report?["reason"] == refusal)
        #expect(after == before, "resident changed the scratch home")
    }
}
#endif
