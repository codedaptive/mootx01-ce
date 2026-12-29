// LaunchAgent+Uninstall.swift
//
// Stops and removes the mootx01 LaunchAgents.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// Stop and remove the LaunchAgent. Idempotent — safe when nothing is
    /// installed. Call this BEFORE deleting the moot-mgr binary so the running
    /// job is stopped first. When launchctl is refused for this home, no `bootout`
    /// is issued and the plist file is still deleted.
    ///
    /// - Parameter homeDirectory: the user's home directory.
    public static func uninstall(homeDirectory: URL) {
        let fm = FileManager.default
        let plistURL = MootPaths.launchAgentPlistURL(homeDirectory: homeDirectory)
        let target = "gui/\(getuid())/\(MootPaths.launchAgentLabel)"

        _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)

        if (try? fm.destinationOfSymbolicLink(atPath: plistURL.path)) != nil
            || fm.fileExists(atPath: plistURL.path) {
            try? fm.removeItem(at: plistURL)
        }
    }

    /// Stop and remove the resident mootx01 daemon LaunchAgent
    /// (`com.mootx01.daemon`). Idempotent. Call before deleting the binary. When
    /// launchctl is refused for this home, no `bootout` is issued and the plist file
    /// is still deleted.
    public static func uninstallDaemon(homeDirectory: URL) {
        let fm = FileManager.default
        let plistURL = MootPaths.daemonPlistURL(homeDirectory: homeDirectory)
        let target = "gui/\(getuid())/\(MootPaths.daemonLabel)"

        _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)

        if (try? fm.destinationOfSymbolicLink(atPath: plistURL.path)) != nil
            || fm.fileExists(atPath: plistURL.path) {
            try? fm.removeItem(at: plistURL)
        }
    }

    /// Stop and remove the bundle-form Community daemon registration. The
    /// bundle itself is removed later with the placed binary tree; estate and
    /// Keychain data are deliberately untouched. When launchctl is refused for this
    /// home, no `bootout` is issued and the plist file is still deleted.
    public static func uninstallDaemonBundle(homeDirectory: URL) {
        let fm = FileManager.default
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory)
        let target = "gui/\(getuid())/\(DaemonBundle.launchAgentLabel)"

        _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)

        if (try? fm.destinationOfSymbolicLink(atPath: plistURL.path)) != nil
            || fm.fileExists(atPath: plistURL.path) {
            try? fm.removeItem(at: plistURL)
        }
    }
}
#endif
