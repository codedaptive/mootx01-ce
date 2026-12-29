import Foundation
import Testing
import Mootx01TestSupport

private final class FactsCommandBundleFinder {}

/// `mootx01 facts floor` through the built CLI (contract 2.0.0 C17).
/// Parity is pinned by the Rust twin tests in `rust/src/commands/facts.rs`.
@Suite("Facts floor command")
struct FactsCommandTests {
    private func run(_ arguments: [String], estate: URL) throws -> (status: Int32, output: String) {
        let binary = Bundle(for: FactsCommandBundleFinder.self).bundleURL
            .deletingLastPathComponent().appendingPathComponent("mootx01")
        try #require(FileManager.default.isExecutableFile(atPath: binary.path))
        let process = Process()
        process.executableURL = binary
        process.arguments = ["facts", "floor"] + arguments + ["--db", estate.path]
        let output = Pipe()
        process.standardOutput = output
        process.standardError = output
        process.standardInput = FileHandle.nullDevice
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitForExitByPollingIsRunning()
        return (process.terminationStatus, String(decoding: data, as: UTF8.self))
    }

    @Test func floorDefaultsToZeroIsSetReadBackAndRefusedOutsideTheUnitInterval() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("facts-command-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("scratch")
        let fresh = try run([], estate: directory)
        #expect(fresh.status == 0)
        #expect(fresh.output == "0.0\n")
        #expect(try run(["0.35"], estate: directory) == (0, "fact_confidence_floor 0.35\n"))
        #expect(try run([], estate: directory) == (0, "0.35\n"))
        #expect(try run(["1"], estate: directory) == (0, "fact_confidence_floor 1.0\n"))
        for bad in ["1.5", "-0.1", "nan", "high"] {
            let refused = try run([bad], estate: directory)
            #expect(refused.status != 0, "\(bad)")
            #expect(refused.output.contains("invalid floor '\(bad)'"), "\(refused.output)")
        }
        #expect(try run([], estate: directory) == (0, "1.0\n"))
    }
}
