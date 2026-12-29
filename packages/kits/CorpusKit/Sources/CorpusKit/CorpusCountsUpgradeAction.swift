// CorpusCountsUpgradeAction.swift
// Part of the explicit retired-counts upgrade report.

/// The action performed or proposed for one counts row.
public enum CorpusCountsUpgradeAction: Sendable, Equatable {
    /// Inspection found an eligible row without modifying it.
    case wouldDelete
    /// The transaction deleted and verified the row.
    case deleted
    /// The row remains untouched.
    case unchanged
}
