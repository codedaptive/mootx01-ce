// UpgradeAgentsHold+StopRefused.swift
//
// The error `UpgradeAgentsHold.around` throws when a background job will
// not stop.

import Foundation

extension UpgradeAgentsHold {
    /// A job that would not stop; `labels` lists the refused launchd labels
    /// in stop order: daemon, bundle, manager.
    public struct StopRefused: Error, Equatable, CustomStringConvertible {
        public let labels: [String]

        public var description: String {
            "the background services would not stop (\(labels.joined(separator: ", "))), so no binary was placed; they were restarted"
        }
    }
}
