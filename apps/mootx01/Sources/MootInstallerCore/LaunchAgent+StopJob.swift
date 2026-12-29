// LaunchAgent+StopJob.swift
//
// Stopping a LaunchAgent job without removing its plist, so a later
// bootstrap brings it back from the same registration. `stopDaemon`,
// `stopManager` and `stopDaemonBundle` all wait here for launchd to let the
// job go.

#if os(macOS)
import Foundation

extension LaunchAgent {
    /// Stop the management console LaunchAgent (`MootPaths.launchAgentLabel`)
    /// WITHOUT removing its plist, so the upgrade can place the moot-mgr
    /// binary while it is down and bring it back from the same registration.
    /// Same wait as `stopDaemon`, against `homeDirectory`.
    ///
    /// - Returns: `true` once the job is no longer registered; `false` when
    ///   it is still registered after the wait or launchctl is refused for
    ///   `homeDirectory`.
    public static func stopManager(homeDirectory: URL) -> Bool {
        stopJob(label: MootPaths.launchAgentLabel, homeDirectory: homeDirectory)
    }

    /// `bootout` the job, then probe `print` until launchd no longer has it.
    static func stopJob(label: String, homeDirectory: URL) -> Bool {
        let target = "gui/\(getuid())/\(label)"
        _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)
        // Allow up to 60 s for the job to drain active MCP clients and exit.
        for _ in 0..<120 {
            let probe = runLaunchctl(["print", target], homeDirectory: homeDirectory)
            // A refused probe is not "not registered". Nothing was stopped, so it must not
            // read as stopped: the caller would act under a live job.
            if probe.code == launchctlRefusedCode { return false }
            if probe.code != 0 { return true }
            usleep(500_000)
        }
        return false
    }
}
#endif
