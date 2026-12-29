// LaunchAgent+UninstallReport.swift
//
// The two-class uninstall preservation report.

import Foundation

extension LaunchAgent {
    /// The two-class uninstall preservation report.
    public struct UninstallReport: Sendable, Equatable {
        /// The LaunchAgent plist and bundle binaries (service registration
        /// artifacts, not user data — removed by a standard uninstall).
        public let daemonConfiguration: UninstallPreservation
        /// The estate database in Application Support (user data — NEVER
        /// touched by a standard uninstall; explicit purge only).
        public let estateData: UninstallPreservation

        public init(
            daemonConfiguration: UninstallPreservation,
            estateData: UninstallPreservation
        ) {
            self.daemonConfiguration = daemonConfiguration
            self.estateData = estateData
        }
    }
}
