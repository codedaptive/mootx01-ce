// DataRetention+ExistingDbChoice.swift
//
// The explicit install-time disposition of a pre-existing estate database.

import Foundation

extension DataRetention {
    /// Explicit disposition of a pre-existing estate database at install
    /// time (`--reuse-db` / `--replace-db`).
    public enum ExistingDbChoice: Equatable {
        case reuse
        case replace
    }
}
