// CorpusCountsUpgradeReport.swift
// Part of the explicit retired-counts upgrade report.

/// Deterministic, non-persisted observations from an explicit upgrade operation.
public struct CorpusCountsUpgradeReport: Sendable, Equatable {
    /// Counts observations sorted by UTF-8 model identifier and version.
    public let observations: [CorpusCountsUpgradeObservation]
}
