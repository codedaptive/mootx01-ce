// DataRetention+DbDecision.swift
//
// What the reinstall phase decided about an existing database.

import Foundation

extension DataRetention {
    /// What the reinstall phase decided.
    public enum DbDecision: Equatable {
        /// Proceed without touching anything (with the printed reason).
        case untouched(String)
        /// Adopt the existing database; reset the moot-mgr store.
        case reuse
        /// Trash the default estate + moot-mgr store for a fresh start.
        case replace
        /// The user was asked to confirm destruction and did not type 'yes'.
        case aborted
    }
}
