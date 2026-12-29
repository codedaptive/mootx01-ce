// InstallConvergence+Agents.swift
//
// Step 6 of the install routine: restart the installed background agents.

import AriaMCP
import Foundation
import MootInstallerCore
import MootProductIdentity

extension InstallConvergence {
    /// Step 6. Restart the installed background agents.
    ///
    /// macOS: launchctl through `LaunchAgent.restart()`, from the existing
    /// registration. Linux: `systemctl restart mootx01`, with a
    /// manual-restart message when systemd is absent or the call fails.
    static func restartAgents(home: URL) {
        print("\nRestarting background services\u{2026}")
        #if os(macOS)
        switch LaunchAgent.restart(homeDirectory: home) {
        case .installed(_, let dashboardURL):
            print("  \u{2713} Daemon and management console restarted.")
            print("  \u{2713} Dashboard: \(dashboardURL)")
        case .installedDisabled:
            // restart() never returns this case (it belongs to the disabled
            // bundle-form install), but the vocabulary is one enum.
            print("  \u{24D8} Daemon bundle registration is disabled-install; nothing to restart.")
        case let .launchctlFailed(msg):
            print("  \u{2717} launchctl error: \(msg)")
            print("    Restart manually: launchctl kickstart -k gui/$(id -u)/com.mootx01.daemon")
        case .binaryNotFound:
            print("  \u{24D8} No launchd agents found \u{2014} run `mootx01 install` first.")
        }
        #elseif os(Linux)
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/systemctl")
        proc.arguments = ["restart", "mootx01"]
        do {
            try proc.run()
            proc.waitUntilExitByPolling()
            if proc.terminationStatus != 0 {
                print("  \u{24D8} Restart the daemon manually: systemctl restart mootx01")
            }
        } catch {
            print("  \u{24D8} Restart the daemon manually: systemctl restart mootx01")
        }
        #else
        print("  \u{24D8} Non-macOS/Linux: restart the daemon manually.")
        #endif
    }
}
