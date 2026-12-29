import Foundation

/// How well a ranked recall result separates its top hit from the rest.
public enum DiscriminationLevel: Sendable, Equatable {
    /// Fewer than two results — nothing to compare.
    case single
    /// Top result is clearly separated from the second (topGap >= HIGH_MARGIN).
    case high
    /// Partial separation — some evidence of a best hit.
    case medium
    /// Top results are within epsilon — the list is effectively unranked.
    case low
    /// Query had distinctive tokens (numbers or proper nouns) but no candidate
    /// contained any of them — the recall set is a confident non-match.
    case notFound
}
