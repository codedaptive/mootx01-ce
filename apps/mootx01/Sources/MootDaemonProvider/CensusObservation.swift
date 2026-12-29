/// A complete census snapshot for judgment.
public struct CensusObservation: Sendable, Equatable {
    /// Every observed NON-canonical candidate record (absent mains included —
    /// the judge filters).
    public let candidates: [CensusCandidateRecord]
    /// The canonical App Group default record, or `nil` when absent.
    public let canonical: CensusCandidateRecord?
    /// Named sibling databases (`databases/<name>`) — REPORTED, never
    /// candidates, never blockers. Names only, no paths.
    public let siblings: [String]

    public init(
        candidates: [CensusCandidateRecord],
        canonical: CensusCandidateRecord?,
        siblings: [String]
    ) {
        self.candidates = candidates
        self.canonical = canonical
        self.siblings = siblings
    }
}
