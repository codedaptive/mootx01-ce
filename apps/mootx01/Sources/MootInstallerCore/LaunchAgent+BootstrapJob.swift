// LaunchAgent+BootstrapJob.swift
//
// Loads a written plist: bootout, bootstrap, verify, kickstart.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// bootout → bootstrap (legacy load fallback) → kickstart for a written
    /// plist. Shared by `install`, `installDaemon`, `restart`, `startDaemon`,
    /// `activateDaemonBundleEnabled` and `bootstrapDaemonBundle`, so every path
    /// loads a job the same way. Internal so those extensions in their own
    /// files can call it. A job that is already gone (booted out) is
    /// bootstrapped the same way.
    /// `startDaemon` reaches it when a daemon plist exists, which is how
    /// `mootx01 enable` and `disable` restart the daemon.
    ///
    /// When `launchctlPermitted` refuses the home, it returns `(false, detail)` before
    /// any launchctl call. The detail carries `launchctlRefusalMarker`.
    static func bootstrapJob(plistURL: URL, label: String, homeDirectory: URL) -> (ok: Bool, detail: String) {
        // Checked before the first call. Every step below would be refused the same way,
        // and the verify loop would spend its 300 ms sleeps re-trying a call that cannot
        // succeed. The refusal detail carries the marker, so the caller can tell it apart.
        guard launchctlPermitted(homeDirectory: homeDirectory) else {
            return (false, refusalDetail(homeDirectory: homeDirectory))
        }
        let domain = "gui/\(getuid())"
        let target = "\(domain)/\(label)"
        // Tear down any prior instance so bootstrap doesn't fail "already loaded".
        _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)
        // bootout is ASYNCHRONOUS — and worse than a failed bootstrap: a
        // bootout completing late can tear down the freshly bootstrapped
        // replacement job (observed live: install verified the job loaded,
        // and moments later launchd had nothing). Wait until launchd actually
        // reports the job gone before bootstrapping the new one.
        var teardownDone = false
        for _ in 1...20 {
            if runLaunchctl(["print", target], homeDirectory: homeDirectory).code != 0 {
                teardownDone = true
                break
            }
            usleep(250_000)  // 250 ms; up to 5 s for the teardown to finish
        }
        // If the old job persists after 5 s, try one more forced bootout.
        // Without this, bootstrap fails on "already loaded" and the verify
        // step sees the STALE job, falsely reporting success.
        if !teardownDone {
            _ = runLaunchctl(["bootout", target], homeDirectory: homeDirectory)
            usleep(500_000)
            teardownDone = runLaunchctl(["print", target], homeDirectory: homeDirectory).code != 0
        }
        if !teardownDone {
            return (false, "prior job still registered after bootout; launchd teardown timed out")
        }
        // Bootstrap with verify-and-retry: after each attempt, confirm launchd
        // actually has the job before declaring success. A bootstrap or load
        // call must have succeeded at least once — print alone is not proof
        // of the new job.
        var lastDetail = ""
        for attempt in 1...5 {
            var loaded = false
            let boot = runLaunchctl(["bootstrap", domain, plistURL.path], homeDirectory: homeDirectory)
            if boot.code == 0 {
                loaded = true
            } else {
                let legacy = runLaunchctl(["load", "-w", plistURL.path], homeDirectory: homeDirectory)
                if legacy.code == 0 {
                    loaded = true
                } else {
                    lastDetail = (boot.output.isEmpty ? legacy.output : boot.output)
                        .trimmingCharacters(in: .whitespacesAndNewlines)
                }
            }
            // Verify: bootstrap/load succeeded AND launchd sees the job.
            if loaded, runLaunchctl(["print", target], homeDirectory: homeDirectory).code == 0 {
                // RunAtLoad already started it; kickstart makes "running now" explicit.
                _ = runLaunchctl(["kickstart", "-k", target], homeDirectory: homeDirectory)
                return (true, "")
            }
            if attempt < 5 { usleep(300_000) }  // 300 ms before retrying
        }
        return (false, lastDetail.isEmpty ? "job not registered after 5 bootstrap attempts" : lastDetail)
    }
}
#endif
