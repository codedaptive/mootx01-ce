#if os(macOS)
import Darwin
import Foundation
import MootDaemonProvider
import Mootx01TestSupport
import Testing

@Suite(.sharesProcessEnvironment) struct ResidentLivenessExitClosedStderrTests {
    @Test func closedStderrStillReportsRemovesMarkerAndExits75() throws {
        guard let binary = contractHostBinary() else {
            Issue.record("mootx01-daemon-contract-host binary not found")
            return
        }
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer { try? FileManager.default.removeItem(at: root) }
        let marker = root.appendingPathComponent("marker")
        try Data("marker".utf8).write(to: marker)

        let stdout = Pipe()
        let stderr = Pipe()
        try stderr.fileHandleForReading.close()
        let process = Process()
        process.executableURL = binary
        var environment = ProcessInfo.processInfo.environment
        environment["MOOT_CONTRACT_TEST_GATE_LIVENESS_MARKER"] = marker.path
        process.environment = environment
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = stdout
        process.standardError = stderr
        try process.run()

        let deadline = DispatchTime.now() + .seconds(60)
        while process.isRunning && DispatchTime.now() < deadline {
            usleep(10_000)
        }
        guard !process.isRunning else {
            process.terminate()
            if process.isRunning { kill(process.processIdentifier, SIGKILL) }
            Issue.record("gate-liveness probe did not exit within 60 seconds")
            return
        }
        let output = stdout.fileHandleForReading.readDataToEndOfFile()
        let reason = "gate-liveness: no request completed for 930s with the request gate full (bound 900s, maxConcurrent 1, maxQueued 0)"
        let expected = "{\"mode\":\"resident\",\"moduleDigest\":\"\(ProviderSelfReport.moduleDigest())\",\"outcome\":\"gate-liveness-exit\",\"reason\":\"\(reason)\"}\n"
        #expect(process.terminationReason == .exit)
        #expect(process.terminationStatus == 75)
        #expect(output == Data(expected.utf8))
        #expect(!FileManager.default.fileExists(atPath: marker.path))
    }
}
#endif
