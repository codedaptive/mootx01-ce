// MigrationDivergence.swift
//
// A data-transfer type the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - MigrationDivergence

/// A single entry from an `ExternalCorpus` that could not be recalled
/// from the estate during `verifyMigration`.
///
/// Returned inside `MigrationVerification.diverged`. The caller can
/// inspect the list to determine which entries need to be re-imported or
/// manually reconciled.
public struct MigrationDivergence: Sendable {
    /// The `ExternalEntry.id` of the entry that could not be recalled.
    public let entryID: String
    /// A human-readable description of the failure. Typically "not found
    /// in recall results"; future implementations may include "content
    /// hash mismatch" when content-level verification is added.
    public let reason: String

    public init(entryID: String, reason: String) {
        self.entryID = entryID
        self.reason = reason
    }
}
