#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing

@Suite("mootai compile binary")
struct MootAICompileBinaryTests {
    @Test(arguments: ["cpu", "default", "invalid"])
    func mootAICompile(_ scenario: String) throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-compile-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }

        let process = Process()
        process.executableURL = try productMootAI()
        switch scenario {
        case "cpu": process.arguments = ["compile", directory.path, "--unit", "cpu"]
        case "default": process.arguments = ["compile", directory.path]
        default: process.arguments = ["compile", "--unit", "tpu", directory.path]
        }
        let stdout = Pipe()
        process.standardOutput = stdout
        process.standardError = FileHandle.nullDevice
        try process.run()
        let output = stdout.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()

        if scenario == "invalid" {
            #expect(process.terminationStatus != 0)
            return
        }
        #expect(process.terminationStatus == 0)
        var lines = String(decoding: output, as: UTF8.self).split(separator: "\n", omittingEmptySubsequences: false)
        if lines.last == "" { lines.removeLast() }
        let units = scenario == "cpu" ? ["cpu"] : ["neural-engine", "gpu", "cpu"]
        #expect(lines.count == units.count)
        for (line, unit) in zip(lines, units) {
            let prefix = "\(directory.lastPathComponent) on \(unit): failed, "
            #expect(line.hasPrefix(prefix))
            #expect(line.count > prefix.count)
        }
    }
}
#endif
