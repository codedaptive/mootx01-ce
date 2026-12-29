// LaunchAgent+DaemonPortObservation.swift
//
// What the status surface observed about the resident port.

import Foundation

extension LaunchAgent {
    /// What the status surface observed about the resident port.
    public enum DaemonPortObservation: String, Sendable, Equatable {
        /// Nothing answers.
        case unbound
        /// Something accepts a TCP connection — which proves NOTHING about
        /// identity or readiness (port liveness never elects).
        case answering
    }
}
