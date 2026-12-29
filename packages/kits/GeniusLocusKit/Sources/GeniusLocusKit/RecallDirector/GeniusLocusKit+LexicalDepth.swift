// The lexical depth test seam: lowers this coordinator's `lexicalDepth` so a
// test can push a row past the unionBest lexical lane's cut, which the default
// of 1,000 makes cost more than 1,000 indexed rows to reach.

extension GeniusLocusKit {
    /// Test seam: sets this coordinator's lexical depth, the most rows the
    /// unionBest lexical lane reads. The plan carries it as the bm25 proposal
    /// depth and the fetch reads that deep; other coordinators keep
    /// `SpanRerankStage.lexicalDepth`. The integration tests reach it with
    /// `@testable import GeniusLocusKit`.
    ///
    /// - Precondition: `depth >= 1`; a depth of 0 reads no lexical row.
    func setLexicalDepthForTests(_ depth: Int) {
        precondition(depth >= 1, "lexical depth must be at least 1 (a depth of 0 reads no lexical row)")
        lexicalDepth = depth
    }
}
