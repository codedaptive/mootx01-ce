// DaemonBundle+RunReadOnlyModeTests.swift
//
// Exercise the installed bundle's read-only mode with a real child that fills
// stderr before writing its stdout report.

import Darwin
import Dispatch
import Foundation
import Testing
@testable import MootInstallerCore

private final class ReadOnlyModeResult: @unchecked Sendable {
    var value: (code: Int32, output: String?)?
}

@Suite("DaemonBundle: read-only mode drains both pipes")
struct DaemonBundleRunReadOnlyModeTests {
    @Test
    func runReadOnlyModeReturnsWhileChildFillsStderr() throws {
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-readonly-\(UUID().uuidString)", isDirectory: true)
        let executable = DaemonBundle.bundleExecutableURL(homeDirectory: home)
        let pidFile = home.appendingPathComponent("child.pid")
        try FileManager.default.createDirectory(
            at: executable.deletingLastPathComponent(), withIntermediateDirectories: true)
        var canRemoveHome = true
        defer {
            if canRemoveHome { try? FileManager.default.removeItem(at: home) }
        }

        let escapedPIDPath = pidFile.path.replacingOccurrences(of: "'", with: "'\\''")
        let script = """
            #!/bin/sh
            echo $$ > '\(escapedPIDPath)'
            i=0
            while [ "$i" -lt 1024 ]; do
                printf '%0256d' 0 >&2
                i=$((i + 1))
            done
            printf '{"mode":"%s"}\\n' "$1"
            exit 3
            """
        try script.write(to: executable, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: executable.path)

        let result = ReadOnlyModeResult()
        let completed = DispatchSemaphore(value: 0)
        canRemoveHome = false
        DispatchQueue.global().async {
            result.value = DaemonBundle.runReadOnlyMode("census", homeDirectory: home)
            completed.signal()
        }

        // This timeout is a hang guard, not a measure of performance.
        guard completed.wait(timeout: .now() + 60) == .success else {
            Issue.record("runReadOnlyMode deadlocked while the child filled stderr")
            if let pidText = try? String(contentsOf: pidFile, encoding: .utf8),
               let pid = Int32(pidText.trimmingCharacters(in: .whitespacesAndNewlines)) {
                kill(pid, SIGKILL)
            } else {
                Issue.record("Could not read the child PID for cleanup")
            }
            if completed.wait(timeout: .now() + 10) == .success {
                canRemoveHome = true
            } else {
                Issue.record("runReadOnlyMode did not return after child cleanup")
            }
            return
        }
        canRemoveHome = true
        #expect(result.value?.code == 3)
        #expect(result.value?.output == "{\"mode\":\"census\"}")
    }
}
