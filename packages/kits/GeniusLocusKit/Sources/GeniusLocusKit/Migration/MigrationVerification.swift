// MigrationVerification.swift
//
// A data-transfer type the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - MigrationVerification

/// The result of `GeniusLocusKit.verifyMigration(estate:against:now:)`.
///
/// `.identical` means every corpus entry was found in the estate's
/// recall results. `.diverged` carries a list of entries that could
/// not be recalled, indicating content loss or recall-configuration
/// mismatch.
public enum MigrationVerification: Sendable {
    /// Every corpus entry was recalled from the estate. The migration
    /// is complete and content-faithful.
    case identical

    /// One or more corpus entries could not be recalled. Each entry in
    /// the associated array describes what was missing and why.
    case diverged([MigrationDivergence])
}
