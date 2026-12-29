// DataRetention+DataDecision.swift
//
// What the uninstall data phase decided to do.

import Foundation

extension DataRetention {
    /// What the uninstall data phase decided to do.
    public enum DataDecision: Equatable {
        /// Move the data directory to the Trash.
        case trash
        /// Leave the data in place; the payload is the printed reason.
        case leave(String)
        /// The user was asked to confirm destruction and did not type 'yes'.
        case aborted
    }
}
