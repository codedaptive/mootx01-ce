// LaunchAgent+UninstallPreservation.swift
//
// What uninstall reports about one class of artifacts.

import Foundation

extension LaunchAgent {
    /// What the uninstall surface reports about one class of artifacts
    /// ("removal reports whether daemon configuration and estate
    /// data are retained or removed").
    public enum UninstallPreservation: String, Sendable, Equatable {
        /// No artifact of this class was present — nothing to retain or remove.
        case absent
        /// The artifact is present and will be / was retained (user data;
        /// requires an explicit purge command to remove).
        case retained
        /// The artifact was removed as part of this uninstall operation.
        case removed
    }
}
