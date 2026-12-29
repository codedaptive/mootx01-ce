// UnmappedConcept.swift
//
// A data-transfer type the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - UnmappedConcept

/// A corpus entry that could not be mapped to any estate noun during import.
///
/// Returned in `MigrationReport.unmappedConcepts`. Carries the entry's
/// stable ID and a human-readable reason so the caller can inspect and
/// optionally re-import the entry with corrected content.
public struct UnmappedConcept: Sendable, Codable {
    /// The `ExternalEntry.id` of the entry that could not be mapped.
    public let entryID: String
    /// A human-readable description of why the entry was not mapped.
    /// Examples: "empty content", "content exceeds maximum blob size".
    public let reason: String

    public init(entryID: String, reason: String) {
        self.entryID = entryID
        self.reason = reason
    }
}
