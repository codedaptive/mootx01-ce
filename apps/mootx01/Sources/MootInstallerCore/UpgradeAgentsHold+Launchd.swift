// UpgradeAgentsHold+Launchd.swift
//
// The production hold: launchctl through LaunchAgent for the current user's
// agents.

#if os(macOS)
import Foundation

extension UpgradeAgentsHold {
    /// The launchd hold for `homeDirectory`'s agents; nil when
    /// `LaunchAgent.launchctlPermitted` refuses that home (a scratch home has
    /// no agent of its own to stop, and no launchctl call is made).
    ///
    /// The provider bundle is in the hold only when its installed plist is
    /// the enabled one and the install is not client-only
    /// (`bundleHoldApplies`). It is brought back from that existing plist,
    /// never rewritten.
    public static func launchd(
        homeDirectory: URL,
        restart: @escaping @Sendable () -> Void
    ) -> UpgradeAgentsHold? {
        guard LaunchAgent.launchctlPermitted(homeDirectory: homeDirectory) else { return nil }
        let holdsBundle = bundleHoldApplies(
            plistData: FileManager.default.contents(
                atPath: DaemonBundle.launchAgentPlistURL(homeDirectory: homeDirectory).path),
            enabledPlist: LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: homeDirectory),
            clientOnly: ProviderOwnershipProbe().detect(homeDirectory: homeDirectory).requiresClientOnlyInstall)
        var hold = UpgradeAgentsHold(
            stopDaemon: { LaunchAgent.stopDaemon() },
            stopManager: { LaunchAgent.stopManager(homeDirectory: homeDirectory) },
            restart: restart)
        guard holdsBundle else { return hold }
        hold.stopBundle = { LaunchAgent.stopDaemonBundle(homeDirectory: homeDirectory) }
        hold.restartBundle = {
            UpgradeAgentsHold.restartBundle(
                registered: { LaunchAgent.isDaemonBundleRegistered() },
                gate: { BundleSignatureVerifier.production.gate(homeDirectory: homeDirectory) },
                bootstrap: { LaunchAgent.bootstrapDaemonBundle(homeDirectory: homeDirectory) },
                emit: { print($0) })
        }
        return hold
    }
}
#endif
