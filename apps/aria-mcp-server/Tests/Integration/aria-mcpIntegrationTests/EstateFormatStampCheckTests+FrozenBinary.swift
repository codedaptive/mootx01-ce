import Testing
import Foundation

extension EstateFormatStampCheckTests {
    @Test(arguments: [false, true])
    func binaryStartupFrozenNewSQLiteIsRefusedWithoutWrites(zeroLength: Bool) throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estateDirectory = scratch.appendingPathComponent("frozen-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
        let databaseURL = estateDirectory.appendingPathComponent("estate.sqlite")
        if zeroLength {
            try #require(FileManager.default.createFile(atPath: databaseURL.path, contents: Data()))
        }
        let before = try Self.snapshot(in: estateDirectory)
        let filesBefore = try FileManager.default.contentsOfDirectory(atPath: estateDirectory.path)
            .filter { $0 != "estate.sqlite-shm" }.sorted()

        let run = try Self.runBinary(
            binary, arguments: ["--db", estateDirectory.path], scratch: scratch,
            extraEnvironment: ["MOOTX01_FROZEN": "1"])

        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let fatalLines = run.stderr.split(separator: "\n").filter { $0.hasPrefix("ARIA_MCP fatal:") }
        #expect(fatalLines == ["ARIA_MCP fatal: frozen mode requires an existing estate."], "stderr: \(run.stderr)")
        let after = try Self.snapshot(in: estateDirectory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
        let filesAfter = try FileManager.default.contentsOfDirectory(atPath: estateDirectory.path)
            .filter { $0 != "estate.sqlite-shm" }.sorted()
        #expect(filesAfter == filesBefore, "frozen refusal must not create estate sidecars")
        #expect(FileManager.default.fileExists(atPath: databaseURL.path) == zeroLength)
        #expect(try Self.bytes(at: databaseURL).isEmpty)
    }
}
