import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Upgrade provider bundle hold")
struct UpgradeAgentsHoldBundleTests {
    @Test func registeredBundleNeedsNoGateOrBootstrap() {
        var events: [String] = []
        UpgradeAgentsHold.restartBundle(registered: { events.append("registered"); return true },
            gate: { events.append("gate"); return .verified },
            bootstrap: { events.append("bootstrap"); return (true, "") }, emit: { events.append($0) })
        #expect(events == ["registered"])
    }

    @Test(arguments: [true, false])
    func verifiedBundleBootstrapsAndReportsResult(ok: Bool) {
        var events: [String] = []
        UpgradeAgentsHold.restartBundle(registered: { events.append("registered"); return false },
            gate: { events.append("gate"); return .verified },
            bootstrap: { events.append("bootstrap"); return (ok, "refused") }, emit: { events.append($0) })
        #expect(events == ["registered", "gate", "bootstrap", ok
            ? "  ✓ daemon provider bundle restarted (\(DaemonBundle.launchAgentLabel))"
            : "  ✗ daemon provider bundle restart failed: refused"])
    }

    @Test func unverifiedBundleDoesNotBootstrap() {
        var events: [String] = []
        UpgradeAgentsHold.restartBundle(registered: { false },
            gate: { events.append("gate"); return .unverified(userMessage: "signature rejected") },
            bootstrap: { events.append("bootstrap"); return (true, "") }, emit: { events.append($0) })
        #expect(events == ["gate", "  ⚠ daemon provider bundle not restarted: signature rejected"])
    }

    @Test func absentBundleDoesNotBootstrap() {
        var events: [String] = []
        UpgradeAgentsHold.restartBundle(registered: { false }, gate: { events.append("gate"); return .absent },
            bootstrap: { events.append("bootstrap"); return (true, "") }, emit: { events.append($0) })
        #expect(events == ["gate", "  ⚠ daemon provider bundle not restarted: its executable is missing"])
    }

    @Test func holdRequiresEnabledPlistAndNonClientOnlyMode() {
        let home = URL(fileURLWithPath: "/tmp/upgrade-bundle-test", isDirectory: true)
        let enabled = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: home)
        let disabled = LaunchAgent.makeDaemonBundlePlist(homeDirectory: home)
        #expect(!UpgradeAgentsHold.bundleHoldApplies(plistData: nil, enabledPlist: enabled, clientOnly: false))
        #expect(!UpgradeAgentsHold.bundleHoldApplies(plistData: Data(disabled.utf8), enabledPlist: enabled, clientOnly: false))
        #expect(UpgradeAgentsHold.bundleHoldApplies(plistData: Data(enabled.utf8), enabledPlist: enabled, clientOnly: false))
        #expect(!UpgradeAgentsHold.bundleHoldApplies(plistData: Data(enabled.utf8), enabledPlist: enabled, clientOnly: true))
    }
}
