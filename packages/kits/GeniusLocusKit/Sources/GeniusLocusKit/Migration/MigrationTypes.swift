// MigrationTypes.swift
//
// MigrationReport, the import summary of the GeniusLocusKit migration API.
// It and its sibling data-transfer types (UnmappedConcept, MigrationWarning,
// ParallelCaptureMode, MigrationVerification, MigrationDivergence) and the
// MigrationError enum, each in its own file, are what the migration verbs
// (runParallel, verifyMigration) and their consumers produce and consume —
// no estate logic here.

import Foundation

// MARK: - MigrationReport

/// A migration-summary DTO on the GLK surface. Mass ingestion lives in
/// VaultKit, whose `importVault` returns its own `ImportReport`.
///
/// Summarises a corpus import operation against an estate. Every corpus
/// entry is accounted for: entries that landed in the estate appear in
/// `rowsByNoun`; entries that could not be mapped appear in
/// `unmappedConcepts`. The two counts must sum to `corpus.entries.count`
/// (spec conformance C-13 zero-loss invariant).
public struct MigrationReport: Sendable, Codable {
    /// How many rows of each noun were written into the target estate.
    /// The only key written is `"drawer"`. Other nouns, such as `"kgFact"`
    /// or `"diaryEntry"`, may be added as the schema expands.
    public let rowsByNoun: [String: Int]

    /// Corpus entries that could not be mapped to any estate noun.
    /// Non-empty only when the importer encounters content it cannot
    /// classify — for example, an empty content field. These entries
    /// are not silently dropped; they appear here so the caller can
    /// inspect, triage, and re-import if needed.
    public let unmappedConcepts: [UnmappedConcept]

    /// Non-fatal warnings produced during the import. May include
    /// advisory notes about schema shape, tag normalisation, or
    /// encoding ambiguity. Warnings do not stop the import.
    public let warnings: [MigrationWarning]

    public init(
        rowsByNoun: [String: Int],
        unmappedConcepts: [UnmappedConcept],
        warnings: [MigrationWarning]
    ) {
        self.rowsByNoun = rowsByNoun
        self.unmappedConcepts = unmappedConcepts
        self.warnings = warnings
    }
}
