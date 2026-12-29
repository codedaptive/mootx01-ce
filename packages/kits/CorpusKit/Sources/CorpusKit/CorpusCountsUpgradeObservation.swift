// CorpusCountsUpgradeObservation.swift
// Part of the explicit retired-counts upgrade report.

/// Non-persisted evidence for one raw counts row.
public struct CorpusCountsUpgradeObservation: Sendable, Equatable {
    /// The exact stored model identifier.
    public let modelID: String
    /// The exact stored model version.
    public let modelVersion: String
    /// Lowercase hex of the first up to four payload bytes.
    public let magicHex: String
    /// The fifth payload byte, when present.
    public let formatVersion: UInt8?
    /// The conservative ownership classification.
    public let classification: CorpusCountsUpgradeClassification
    /// The evidence supporting the classification.
    public let reason: CorpusCountsUpgradeReason
    /// The proposed or completed action.
    public let action: CorpusCountsUpgradeAction
    /// Raw exact-key reference count, including invalid non-key fields.
    public let referenceCount: Int
    /// Raw exact-key basis part count; basis bytes are not interpreted.
    public let retiredBasisRowCount: Int
}
