// UpgradeCommand+applyGatekeeperQuarantine.swift
//
// The Gatekeeper quarantine attribute set on remotely installed binaries
// (macOS only).

import Foundation

#if os(macOS)
extension UpgradeCommand {
    /// The Swift remote upgrade path downloads and extracts with URLSession/tar,
    /// which does not mark files as internet downloads. Setting
    /// com.apple.quarantine on remotely installed binaries lets Gatekeeper
    /// assess them on the operator's next launch. This is best-effort
    /// defense-in-depth, not the verification gate: artifact authentication is
    /// the fail-closed minisign check inside ReleaseDownloader.download,
    /// which has already succeeded before any placed binary reaches this tag.
    func applyGatekeeperQuarantine(paths: [String]) {
        let qts = String(Int(Date().timeIntervalSince1970), radix: 16)
        let qval = "0083;\(qts);mootx01-upgrade;"
        for path in paths where FileManager.default.fileExists(atPath: path) {
            let process = Process()
            process.executableURL = URL(fileURLWithPath: "/usr/bin/xattr")
            process.arguments = ["-w", "com.apple.quarantine", qval, path]
            do {
                try process.run()
                process.waitUntilExitByPolling()
                if process.terminationStatus == 0 {
                    print("Quarantine xattr set on \(path) (Gatekeeper will assess on first run)")
                } else {
                    print("Note: could not set quarantine xattr on \(path) — Gatekeeper assessment skipped (non-fatal)")
                }
            } catch {
                print("Note: xattr not found — skipping Gatekeeper quarantine tagging (non-fatal)")
                return
            }
        }
    }
}
#endif
