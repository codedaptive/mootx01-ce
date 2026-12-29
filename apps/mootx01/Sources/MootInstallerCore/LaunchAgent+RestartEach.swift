// LaunchAgent+RestartEach.swift
//
// The restart order `LaunchAgent.restart` follows: the daemon, then moot-mgr,
// each attempted whatever the other did, so a failed daemon restart never
// leaves the console down.

#if os(macOS)
import Foundation

extension LaunchAgent {
    /// Run `daemon` then `manager`; a nil closure is an absent plist and is
    /// skipped. Returns `installed` when neither failed, else
    /// `.launchctlFailed` naming each failure, the daemon's first, joined by `; `.
    static func restartEach(
        daemon: (() -> (ok: Bool, detail: String))?,
        manager: (() -> (ok: Bool, detail: String))?,
        installed: Status
    ) -> Status {
        var failures: [String] = []
        if let result = daemon?(), !result.ok { failures.append("daemon: \(result.detail)") }
        if let result = manager?(), !result.ok { failures.append("moot-mgr: \(result.detail)") }
        return failures.isEmpty ? installed : .launchctlFailed(failures.joined(separator: "; "))
    }
}
#endif
