// LaunchAgent+Status.swift
//
// The outcome of an install or uninstall attempt.

import Foundation

extension LaunchAgent {
    /// Outcome of an install/uninstall attempt, for caller messaging.
    public enum Status: Sendable, Equatable {
        /// LaunchAgent written and bootstrapped; carries the plist path and
        /// the dashboard URL to print.
        case installed(plistPath: String, dashboardURL: String)
        /// The DISABLED bundle-form LaunchAgent plist was written and verified
        /// by readback; deliberately NOT bootstrapped. Carries the plist path.
        case installedDisabled(plistPath: String)
        /// No moot-mgr binary to point the agent at (dev build of mootx01
        /// alone, or a non-macOS install).
        case binaryNotFound
        /// `launchctl` (or the plist write) failed; carries the diagnostic.
        case launchctlFailed(String)
    }
}
