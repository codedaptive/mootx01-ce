// LaunchAgent+DaemonRegistrationObservation.swift
//
// What the status surface observed about the bundle registration.

import Foundation

extension LaunchAgent {
    /// What the status surface observed about the bundle registration.
    public enum DaemonRegistrationObservation: String, Sendable, Equatable {
        /// No registration found.
        case none
        /// A LaunchAgent registration exists.
        case registered
    }
}
