/// A per-unit score signal. The raw value is the score column's name.
public enum ScoreSignal: String, Sendable, Equatable, Codable, CaseIterable {
    /// CorpusKit BM25 over the members, scoped to them.
    case bm25
    /// The best span cosine per member from the resident span vectors.
    case span
    /// Membership in the memories of the facts the query matches.
    case fact
}
