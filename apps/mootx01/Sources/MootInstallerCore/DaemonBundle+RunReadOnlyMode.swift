// DaemonBundle+RunReadOnlyMode.swift
//
// Running one read-only mode of the installed daemon bundle executable and
// capturing its one-line JSON report, for `install`, `upgrade` and the
// provider ownership probe. Both pipes are drained at the same time, then the
// child is waited for.

import Foundation

extension DaemonBundle {
    /// Run one READ-ONLY mode of the installed daemon bundle executable and
    /// capture its single-line JSON report. Shared by `install`, `upgrade` and
    /// the provider ownership probe so they cannot drift (and so the
    /// drain/wait ordering is correct in exactly one place).
    ///
    /// stdout and stderr are drained to EOF at the same time: stderr on a
    /// background queue, stdout on the calling thread. A child that fills
    /// either pipe's buffer blocks in its write until the parent reads it, so
    /// reading the pipes one after the other deadlocks when the unread one
    /// fills (a census report on a machine with many candidates is not
    /// guaranteed to be small, nor is the daemon's stderr). Only after both
    /// drains finish is the child waited for with `waitUntilExitByPolling()`.
    /// stderr's bytes are discarded.
    ///
    /// - Parameters:
    ///   - mode: A read-only shell mode (`census`, `self-report`,
    ///     `owner-status`). Never a mode with side effects.
    ///   - homeDirectory: The user's home directory.
    /// - Returns: `(-1, nil)` when the executable is missing or cannot be
    ///   started; otherwise the exit code and the trimmed stdout line (nil
    ///   when empty).
    public static func runReadOnlyMode(
        _ mode: String, homeDirectory: URL
    ) -> (code: Int32, output: String?) {
        let executable = bundleExecutableURL(homeDirectory: homeDirectory)
        guard FileManager.default.isExecutableFile(atPath: executable.path) else {
            return (-1, nil)
        }
        let process = Process()
        process.executableURL = executable
        process.arguments = [mode]
        let outPipe = Pipe()
        let errPipe = Pipe()
        process.standardOutput = outPipe
        process.standardError = errPipe
        do {
            try process.run()
        } catch {
            return (-1, nil)
        }
        let errHandle = errPipe.fileHandleForReading
        let errDone = DispatchSemaphore(value: 0)
        // The stderr drain runs at the calling thread's QoS: the caller blocks
        // on errDone, and a semaphore lends no QoS boost, so a lower-QoS drain
        // could be scheduled late under load. On Linux, which has no QoS, the
        // drain uses .default.
        #if canImport(Darwin)
        let drainQoS = DispatchQoS.QoSClass(rawValue: qos_class_self()) ?? .default
        #else
        let drainQoS = DispatchQoS.QoSClass.default
        #endif
        DispatchQueue.global(qos: drainQoS).async {
            _ = errHandle.readDataToEndOfFile()
            errDone.signal()
        }
        let outData = outPipe.fileHandleForReading.readDataToEndOfFile()
        errDone.wait()
        process.waitUntilExitByPolling()
        let text = String(data: outData, encoding: .utf8)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return (process.terminationStatus, (text?.isEmpty ?? true) ? nil : text)
    }
}
