// LaunchAgent+RunLaunchctl.swift
//
// The one place /bin/launchctl is executed.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// Run `/bin/launchctl` with `args`; capture combined stdout+stderr and
    /// the exit code. launchctl is the only supported control surface for
    /// per-user LaunchAgents, and this is the only place it is executed.
    ///
    /// `homeDirectory` is the home the calling operation acts on. A call that
    /// `launchctlPermitted` refuses is never issued: the executor is not consulted
    /// and no process starts. The refusal returns `launchctlRefusedCode` with a
    /// detail that carries `launchctlRefusalMarker`. Otherwise the call goes to the
    /// bound `launchctlExecutor`, or to /bin/launchctl when none is bound.
    static func runLaunchctl(_ args: [String], homeDirectory: URL) -> (code: Int32, output: String) {
        guard launchctlPermitted(homeDirectory: homeDirectory) else {
            return (launchctlRefusedCode, refusalDetail(homeDirectory: homeDirectory))
        }
        if let executor = launchctlExecutor {
            return executor(args)
        }
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/bin/launchctl")
        proc.arguments = args
        let pipe = Pipe()
        proc.standardOutput = pipe
        proc.standardError = pipe
        do {
            try proc.run()
            proc.waitUntilExitByPolling()
            let data = pipe.fileHandleForReading.readDataToEndOfFile()
            return (proc.terminationStatus, String(data: data, encoding: .utf8) ?? "")
        } catch {
            return (-1, "\(error)")
        }
    }
}
#endif
