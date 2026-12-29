// CorpusCountsUpgradeReason.swift
// Part of the explicit retired-counts upgrade report.

/// Evidence explaining the conservative upgrade decision.
public enum CorpusCountsUpgradeReason: Sendable, Equatable {
    /// The stock retired Random Indexing writer owns the frame.
    case stockRetiredRI
    /// The stock retired LSA writer owns the frame.
    case stockRetiredLSA
    /// The key belongs to the current generation.
    case currentGeneration
    /// The key is not a supported stock identity.
    case unsupportedIdentity
    /// The header is not the supported historical format.
    case unsupportedFormat
    /// The empty invalidation sentinel must survive.
    case sentinel
    /// The embedded projection seed is not stock.
    case seedMismatch
    /// The embedded identity differs from the row key.
    case identityMismatch
    /// The historical frame is incomplete or structurally invalid.
    case malformedFrame
    /// Exact-generation references prevent deletion.
    case referencesPresent
}
