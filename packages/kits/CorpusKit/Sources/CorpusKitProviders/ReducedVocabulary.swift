// ReducedVocabulary.swift — the frozen reduced vocabulary that
// `selectReducedVocabulary` returns (see selectReducedVocabulary.swift).

import Foundation

/// A frozen reduced vocabulary: the ordered kept terms plus the maps needed to
/// (a) remap full-vocab TF rows to reduced columns at train time, and
/// (b) map query terms to reduced columns at projection time.
public struct ReducedVocabulary: Sendable {
    /// Kept terms in reduced-column order (column i == `keptTerms[i]`).
    public let keptTerms: [String]
    /// term → reduced column — the projection / serialization map.
    public let termToColumn: [String: Int]
    /// full-vocab index → reduced column — remaps TF rows at train time.
    public let fullIndexToColumn: [Int: Int]
    /// Number of reduced columns.
    public var size: Int { keptTerms.count }
}
