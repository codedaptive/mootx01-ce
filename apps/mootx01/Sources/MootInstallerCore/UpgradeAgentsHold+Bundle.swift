// UpgradeAgentsHold+Bundle.swift
//
// The two decisions the launchd hold makes about the daemon provider
// bundle: whether the hold covers it, and how it is brought back.

import Foundation

extension UpgradeAgentsHold {
    /// True only when the installed bundle plist is byte for byte the
    /// enabled plist (an enabled, launchd-managed provider) and the install
    /// is not client-only (MOOTx01-App's resident provider owns the estate).
    static func bundleHoldApplies(plistData: Data?, enabledPlist: String, clientOnly: Bool) -> Bool {
        plistData == Data(enabledPlist.utf8) && !clientOnly
    }

    /// Bring the bundle back after the hold. A job launchd still has needs
    /// nothing. Otherwise the bundle is bootstrapped from its existing plist
    /// only when its signature verifies; an unverified or missing executable
    /// is left stopped, and the line says why.
    static func restartBundle(
        registered: () -> Bool,
        gate: () -> BundleCensusGate,
        bootstrap: () -> (ok: Bool, detail: String),
        emit: (String) -> Void
    ) {
        guard !registered() else { return }
        switch gate() {
        case .verified:
            let result = bootstrap()
            emit(result.ok
                ? "  ✓ daemon provider bundle restarted (\(DaemonBundle.launchAgentLabel))"
                : "  ✗ daemon provider bundle restart failed: \(result.detail)")
        case .unverified(let message):
            emit("  ⚠ daemon provider bundle not restarted: \(message)")
        case .absent:
            emit("  ⚠ daemon provider bundle not restarted: its executable is missing")
        }
    }
}
