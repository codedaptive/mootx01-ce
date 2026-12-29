// MigrationWarning.swift
//
// A data-transfer type the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - MigrationWarning

/// A non-fatal advisory produced during a migration import.
///
/// Warnings are purely informational. The import continues when a warning
/// is emitted; the caller can inspect the warning list after the operation
/// completes. A warning is not a sign of data loss — unmappable entries
/// go to `MigrationReport.unmappedConcepts`, not to warnings.
public struct MigrationWarning: Sendable, Codable {
    /// A human-readable description of the advisory condition.
    public let message: String

    public init(message: String) {
        self.message = message
    }
}
