// LaunchAgent+StopDaemonBundle.swift
//
// Stopping and bringing back the daemon provider bundle
// (`DaemonBundle.launchAgentLabel`) around an upgrade, from its existing
// plist: neither call rewrites the plist.

#if os(macOS)
import Foundation

extension LaunchAgent {
    /// Stop the provider bundle job WITHOUT removing its plist. Same wait as
    /// `stopDaemon`, against `homeDirectory`.
    ///
    /// - Returns: `true` once the job is no longer registered; `false` when
    ///   it is still registered after the wait or launchctl is refused for
    ///   `homeDirectory`.
    public static func stopDaemonBundle(homeDirectory: URL) -> Bool {
        stopJob(label: DaemonBundle.launchAgentLabel, homeDirectory: homeDirectory)
    }

    /// True when launchd currently has the provider bundle job registered
    /// (`launchctl print` exits 0). False when `launchctlPermitted` refuses
    /// the home: no launchctl is issued then.
    static func isDaemonBundleRegistered() -> Bool {
        runLaunchctl(["print", "gui/\(getuid())/\(DaemonBundle.launchAgentLabel)"],
                     homeDirectory: FileManager.default.homeDirectoryForCurrentUser).code == 0
    }

    /// Bootstrap the provider bundle from the plist already installed at
    /// `DaemonBundle.launchAgentPlistURL`, unlike `activateDaemonBundleEnabled`,
    /// which writes the plist first.
    static func bootstrapDaemonBundle(homeDirectory: URL) -> (ok: Bool, detail: String) {
        bootstrapJob(
            plistURL: DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory),
            label: DaemonBundle.launchAgentLabel,
            homeDirectory: homeDirectory)
    }
}
#endif
