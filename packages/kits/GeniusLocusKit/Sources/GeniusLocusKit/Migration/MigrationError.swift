// MigrationError.swift
//
// The error enum the migration verbs of the GeniusLocusKit migration API
// (runParallel, verifyMigration) produce and consume — no estate logic here.

import Foundation

// MARK: - MigrationError

/// Errors produced by the migration API surface on `GeniusLocusKit`.
///
/// Declared as a standalone enum (not an extension on `GeniusLocusKitError`)
/// because Swift does not permit adding enum cases via extension. The
/// migration surface is additive and isolated; mixing its errors into
/// `GeniusLocusKitError` would widen the estate-level error space for
/// all callers, not only migration callers.
public enum MigrationError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The `ExternalCorpus` could not be read or decoded. The associated
    /// `reason` carries the underlying failure description.
    case corpusUnreadable(reason: String)

    /// A capture was attempted on a `ParallelRunHandle` after `stop()`
    /// was called. The handle is permanently stopped; a new parallel run
    /// must be started.
    case parallelRunStopped

    /// The target estate referenced by a migration verb is not open in
    /// the kit. Typically indicates a lifecycle mismatch — the estate
    /// was closed before the migration completed.
    case targetEstateNotOpen

    public var description: String {
        switch self {
        case .corpusUnreadable(let reason):
            return "MigrationError.corpusUnreadable: \(reason)"
        case .parallelRunStopped:
            return "MigrationError.parallelRunStopped: capture attempted on a stopped parallel run handle"
        case .targetEstateNotOpen:
            return "MigrationError.targetEstateNotOpen: target estate is not open in this kit"
        }
    }
}
