// LaunchAgent+DaemonLifecycle.swift
//
// Restarts both agents, and checks, stops and starts the resident daemon.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// Restart both mootx01 background agents (daemon + moot-mgr console) using
    /// their already-written plists. Called by `mootx01 upgrade` after the binary
    /// has been replaced — the plist paths and env do not change, so no rewrite
    /// is needed.
    ///
    /// Each agent whose plist exists is restarted, the daemon first and then
    /// moot-mgr (so the console reconnects to the fresh daemon); a failed
    /// daemon restart does not skip moot-mgr (`restartEach`). Returns
    /// `.installed` (dashboardURL is the moot-mgr URL) when neither failed,
    /// or `.launchctlFailed` naming each agent that failed.
    public static func restart(homeDirectory: URL) -> Status {
        let daemonPlist = MootPaths.daemonPlistURL(homeDirectory: homeDirectory)
        let mgrPlist    = MootPaths.launchAgentPlistURL(homeDirectory: homeDirectory)
        let fm = FileManager.default
        return restartEach(
            daemon: fm.fileExists(atPath: daemonPlist.path)
                ? { bootstrapJob(plistURL: daemonPlist, label: MootPaths.daemonLabel, homeDirectory: homeDirectory) }
                : nil,
            manager: fm.fileExists(atPath: mgrPlist.path)
                ? { bootstrapJob(plistURL: mgrPlist, label: MootPaths.launchAgentLabel, homeDirectory: homeDirectory) }
                : nil,
            installed: .installed(plistPath: daemonPlist.path, dashboardURL: defaultDashboardURL))
    }

    /// True when launchd currently has the resident daemon job registered.
    /// `launchctl print` on the service target exits 0 only for a loaded job.
    /// Also false when `launchctlPermitted` refuses the home. No launchctl is issued in
    /// that case, so the answer is a refusal, not an observation of launchd.
    public static func isDaemonRunning() -> Bool {
        runLaunchctl(["print", "gui/\(getuid())/\(MootPaths.daemonLabel)"],
                     homeDirectory: FileManager.default.homeDirectoryForCurrentUser).code == 0
    }

    /// Stop the resident daemon WITHOUT removing its plist, so a later
    /// `startDaemon`/`restart` can bring it back from the same registration.
    ///
    /// Callers: the estate encryption migration, whose swap must run
    /// stop → rename → start, and the upgrade's agent hold
    /// (`UpgradeAgentsHold.launchd`), which stops the daemon before binaries
    /// are placed and restarts it after. `restart()` (bootout+bootstrap in
    /// one call) cannot express either, and `uninstallDaemon` would delete
    /// the plist the restart needs. Waits up to 60 s for the launchd teardown
    /// to complete: a rename or a binary swap under a still-live daemon is
    /// the race this method prevents.
    ///
    /// - Returns: `true` once the job is no longer registered.
    public static func stopDaemon() -> Bool {
        stopJob(label: MootPaths.daemonLabel, homeDirectory: FileManager.default.homeDirectoryForCurrentUser)
    }

    /// Start the resident daemon from its existing plist. Counterpart of
    /// `stopDaemon()`; a no-op success when no daemon plist is installed
    /// (nothing was running before, nothing needs to come back).
    public static func startDaemon(homeDirectory: URL) -> Bool {
        let plistURL = MootPaths.daemonPlistURL(homeDirectory: homeDirectory)
        guard FileManager.default.fileExists(atPath: plistURL.path) else { return true }
        return bootstrapJob(plistURL: plistURL, label: MootPaths.daemonLabel, homeDirectory: homeDirectory).ok
    }
}
#endif
