// LaunchAgent+InstallationBlockedReason.swift
//
// Why a daemon-bundle installation is blocked.

import Foundation

extension LaunchAgent {
    /// The reason an installation is blocked. Each case is a distinct,
    /// diagnosable failure mode; no case conflates two problems
    /// ("a broken or incompatible installation produces a typed blocked state").
    public enum InstallationBlockedReason: String, Sendable, Equatable {
        /// No plist file at the expected location.
        case missingPlist
        /// Plist present, but its content does not match the enabled
        /// generator's canonical output for this home directory — written by a
        /// different version, manually edited, or partially written.
        case plistContentMismatch
        /// Plist content matches, but the executable path it names is absent.
        case missingExecutable
        /// Plist and executable present, but the file at the executable
        /// path is not executable (wrong permissions, not a regular file,
        /// or a directory in place of it).
        case executableNotExecutable
    }
}
