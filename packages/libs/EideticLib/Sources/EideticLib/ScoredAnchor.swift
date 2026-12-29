import LatticeLib

/// A view over an unchanged deterministic anchor and a caller-validated
/// accepted filing result. No estate read, classifier call or mutation occurs.
public struct ScoredAnchor: Sendable, Equatable {
    /// The anchor this view wraps. Scoring does not change it.
    public let anchor: Anchor
    /// The scored result the caller supplied, or nil when there is none.
    public let suggestion: LatticeScoreResult?
    /// The first code in `suggestion.scores`, set only when `disposition`
    /// is `.scored`.
    public let suggestedCode: String?
    /// Whether `suggestedCode` equals `anchor.code`. Nil, not false,
    /// when there is no suggested code.
    public let agreement: Bool?
    /// The disposition of `suggestion`, or nil when there is no suggestion.
    public let disposition: LatticeScoreDisposition?
}

public extension EideticLib {
    /// Builds a `ScoredAnchor` over `anchor` and `suggestion`. The anchor
    /// is passed through unchanged.
    static func scoredAnchor(anchor: Anchor, suggestion: LatticeScoreResult?) -> ScoredAnchor {
        let code = suggestion?.disposition == .scored ? suggestion?.scores.first?.code : nil
        return ScoredAnchor(anchor: anchor, suggestion: suggestion,
            suggestedCode: code, agreement: code.map { $0 == anchor.code },
            disposition: suggestion?.disposition)
    }
}
