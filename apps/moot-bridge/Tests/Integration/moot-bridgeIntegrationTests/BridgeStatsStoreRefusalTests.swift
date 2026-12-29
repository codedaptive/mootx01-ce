import Foundation
import Testing

@Suite("moot-bridge stats store refusal", .timeLimit(.minutes(1)))
struct BridgeStatsStoreRefusalTests {
    @Test func refusesVersionSixBeforeReadyWithoutWriting() async throws {
        let fixture = try #require(Bundle.module.url(
            forResource: "stats-v6", withExtension: "sqlite", subdirectory: "Fixtures"
        ))
        let manager = FileManager.default
        let directory = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try manager.createDirectory(at: directory, withIntermediateDirectories: false)
        defer { try? manager.removeItem(at: directory) }

        let store = directory.appendingPathComponent("stats.sqlite")
        try manager.copyItem(at: fixture, to: store)
        let script = directory.appendingPathComponent("stub.awk")
        let configURL = directory.appendingPathComponent("bridge.json")
        try stubProgram.write(to: script, atomically: true, encoding: .utf8)
        try config(stubScript: script.path).write(to: configURL, atomically: true, encoding: .utf8)

        let log = directory.appendingPathComponent("stderr")
        try Data().write(to: log)
        let output = try FileHandle(forWritingTo: log)
        defer { try? output.close() }
        let bridge = Process()
        bridge.executableURL = URL(fileURLWithPath: try #require(bridgeBinaryPath()))
        bridge.arguments = ["--config", configURL.path, "--stats-store", store.path]
        bridge.standardInput = FileHandle.nullDevice
        bridge.standardOutput = FileHandle.nullDevice
        bridge.standardError = output
        try bridge.run()
        let exited = try await waitForExit(bridge, within: .seconds(45))
        try #require(exited)

        let stderr = try String(contentsOf: log, encoding: .utf8)
        #expect(bridge.terminationStatus == 1, "stderr:\n\(stderr)")
        #expect(stderr.components(separatedBy: .newlines).contains(
            "moot-bridge error: ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade"
        ))
        #expect(!stderr.contains("[bridge] ready"))
        let original = try Data(contentsOf: fixture)
        let persisted = try Data(contentsOf: store)
        #expect(persisted == original)
        let wal = URL(fileURLWithPath: store.path + "-wal")
        if manager.fileExists(atPath: wal.path) {
            let contents = try Data(contentsOf: wal)
            #expect(contents.isEmpty)
        }
    }
}
