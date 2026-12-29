// EstateEncryptionMigrator+DaemonControl.swift
//
// The launchd production seam for estate encryption. It lives in
// MootInstallerCore because only this module knows how to call LaunchAgent;
// the EstateEncryption library stays harness-portable and knows nothing
// about launchctl.

import EstateEncryption
import Foundation

extension EstateEncryptionMigrator.DaemonControl {
    /// The production seam: launchctl via LaunchAgent.
    ///
    /// When launchctl is not permitted for `homeDirectory` (a scratch home under a test,
    /// for example), the seam fails closed: the daemon is reported running and the stop
    /// is reported failed, the conservative answers. A caller that checks either one then
    /// cannot conclude the daemon is down, and no launchctl call is made.
    public static func launchd(homeDirectory: URL) -> EstateEncryptionMigrator.DaemonControl {
        guard LaunchAgent.launchctlPermitted(homeDirectory: homeDirectory) else {
            return EstateEncryptionMigrator.DaemonControl(
                isRunning: { true },
                stop: { false },
                start: { false })
        }
        return EstateEncryptionMigrator.DaemonControl(
            isRunning: { LaunchAgent.isDaemonRunning() },
            stop: { LaunchAgent.stopDaemon() },
            start: { LaunchAgent.startDaemon(homeDirectory: homeDirectory) })
    }
}
