// CorpusCountsUpgradeClassification.swift
// Part of the explicit retired-counts upgrade report.

/// Ownership classification of a raw maintained-counts row.
public enum CorpusCountsUpgradeClassification: Sendable, Equatable {
    /// A complete stock retired Random Indexing frame.
    case ownedRetiredRI
    /// A complete stock retired LSA frame.
    case ownedRetiredLSA
    /// A row whose ownership is not established.
    case preserved
    /// An owned retired frame with exact-generation references.
    case mixed
}
