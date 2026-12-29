// LaunchAgent+Install.swift
//
// Writes and loads the moot-mgr and resident-daemon LaunchAgents.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// Write the LaunchAgent plist and load + start the job. Idempotent:
    /// any prior instance is booted out first, so re-running `mootx01 install`
    /// cleanly replaces the service.
    ///
    /// - Parameters:
    ///   - mgrBinaryPath: absolute path of the placed `moot-mgr` binary.
    ///   - homeDirectory: the user's home directory.
    /// - Returns: a `Status` describing the outcome for the caller to print.
    public static func install(
        mgrBinaryPath: String,
        homeDirectory: URL
    ) -> Status {
        let fm = FileManager.default
        guard fm.isExecutableFile(atPath: mgrBinaryPath) else {
            return .binaryNotFound
        }

        let plistURL = MootPaths.launchAgentPlistURL(homeDirectory: homeDirectory)
        let logsDir = MootPaths.logsDirURL(homeDirectory: homeDirectory)
        let stdoutPath = logsDir.appendingPathComponent("moot-mgr.out.log").path
        let stderrPath = logsDir.appendingPathComponent("moot-mgr.err.log").path
        let label = MootPaths.launchAgentLabel

        do {
            try fm.createDirectory(at: logsDir, withIntermediateDirectories: true)
            try fm.createDirectory(
                at: plistURL.deletingLastPathComponent(),
                withIntermediateDirectories: true
            )
            let plist = makePlist(
                label: label,
                programArguments: [mgrBinaryPath, "serve"],
                stdoutPath: stdoutPath,
                stderrPath: stderrPath
            )
            try plist.write(to: plistURL, atomically: true, encoding: .utf8)
        } catch {
            return .launchctlFailed("could not write LaunchAgent plist: \(error)")
        }

        let result = bootstrapJob(plistURL: plistURL, label: label, homeDirectory: homeDirectory)
        guard result.ok else { return .launchctlFailed(result.detail) }
        return .installed(plistPath: plistURL.path, dashboardURL: defaultDashboardURL)
    }

    /// Write the resident mootx01 daemon plist (with EnvironmentVariables) and
    /// load + start it under launchd, mirroring `install` but for the
    /// `com.mootx01.daemon` label. The `environment` dict becomes the plist's
    /// `EnvironmentVariables` — at minimum `MOOTX01_HTTP_PORT` (which switches
    /// `mootx01 serve` into resident HTTP mode), plus the data dir and the
    /// stats-store path so the daemon self-reports to moot-mgr out of the box.
    public static func installDaemon(
        binaryPath: String,
        homeDirectory: URL,
        environment: [String: String]
    ) -> Status {
        let fm = FileManager.default
        guard fm.isExecutableFile(atPath: binaryPath) else { return .binaryNotFound }

        let plistURL = MootPaths.daemonPlistURL(homeDirectory: homeDirectory)
        let logsDir = MootPaths.logsDirURL(homeDirectory: homeDirectory)
        let stdoutPath = logsDir.appendingPathComponent("mootx01-daemon.out.log").path
        let stderrPath = logsDir.appendingPathComponent("mootx01-daemon.err.log").path
        let label = MootPaths.daemonLabel

        do {
            try fm.createDirectory(at: logsDir, withIntermediateDirectories: true)
            try fm.createDirectory(at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true)
            let plist = makePlist(
                label: label,
                programArguments: [binaryPath, "serve"],
                stdoutPath: stdoutPath,
                stderrPath: stderrPath,
                environmentVariables: environment
            )
            try plist.write(to: plistURL, atomically: true, encoding: .utf8)
        } catch {
            return .launchctlFailed("could not write daemon LaunchAgent plist: \(error)")
        }

        let result = bootstrapJob(plistURL: plistURL, label: label, homeDirectory: homeDirectory)
        guard result.ok else { return .launchctlFailed(result.detail) }
        return .installed(plistPath: plistURL.path, dashboardURL: MootPaths.residentEndpointURL)
    }
}
#endif
