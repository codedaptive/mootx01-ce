// LaunchAgent+InstallationAssessment.swift
//
// What the status surface observed about the daemon-bundle installation.

import Foundation

extension LaunchAgent {
    /// What the status surface observed about the daemon provider bundle
    /// installation — pure path/plist inspection, no launchd query.
    ///
    /// Produces a typed blocked state when an installation
    /// is present but broken, so the application surface can distinguish a
    /// healthy installation from an incompatible or corrupted one without
    /// crashing or lying.
    public enum InstallationAssessment: Sendable, Equatable {
        /// The installation is consistent: plist exists, executable is present
        /// and executable, and the plist content matches the enabled generator's
        /// expected output for this home directory.
        case ok(plistPath: String, executablePath: String)
        /// The installation is present but broken — a typed blocked state
        /// rather than a crash or a silent success lie.
        case blocked(reason: InstallationBlockedReason)
    }
}
