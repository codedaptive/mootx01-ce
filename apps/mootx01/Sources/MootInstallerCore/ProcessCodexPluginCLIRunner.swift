// ProcessCodexPluginCLIRunner.swift
//
// The live Codex CLI runner. Installer: CodexPluginInstaller.swift.

import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

/// Uses the requested user's Codex configuration; tests substitute a runner.
public struct ProcessCodexPluginCLIRunner: CodexPluginCLIRunning {
    public init() {}

    public func run(arguments: [String], homeDirectory: URL) -> String? {
        let output = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        guard FileManager.default.createFile(atPath: output.path, contents: nil,
            attributes: [.posixPermissions: 0o600]),
            let handle = try? FileHandle(forWritingTo: output) else { return nil }
        defer { try? handle.close(); try? FileManager.default.removeItem(at: output) }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = ["codex"] + arguments
        var environment = ProcessInfo.processInfo.environment
        if homeDirectory.standardizedFileURL != FileManager.default.homeDirectoryForCurrentUser.standardizedFileURL {
            environment["CODEX_HOME"] = homeDirectory.appendingPathComponent(".codex").path
        }
        process.environment = environment
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = handle
        process.standardError = FileHandle.nullDevice
        let finished = DispatchSemaphore(value: 0)
        process.terminationHandler = { _ in finished.signal() }
        do { try process.run() } catch { return nil }
        if finished.wait(timeout: .now() + 60) == .timedOut {
            process.terminate()
            if finished.wait(timeout: .now() + 5) == .timedOut {
                kill(process.processIdentifier, SIGKILL)
                _ = finished.wait(timeout: .now() + 2)
            }
            return nil
        }
        guard process.terminationStatus == 0 else { return nil }
        return try? String(contentsOf: output, encoding: .utf8)
    }
}
