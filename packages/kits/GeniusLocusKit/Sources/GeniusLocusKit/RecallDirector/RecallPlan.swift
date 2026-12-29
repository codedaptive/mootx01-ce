/// The Recall Director's execution plan for a single request.
///
/// Computed before lane recall runs; captures the effective mode and the
/// frontier-K value (how many candidates to retrieve before applying limit).
public struct RecallPlan: Sendable {
    /// The mode the director resolved to (may differ from request.mode
    /// when fallback applies — e.g. `corpusOnly` with no corpus registered
    /// and `allowDegraded` resolves to `effectiveMode: .locusOnly`).
    public let effectiveMode: GLKRecallMode
    /// Candidate retrieval count before scoring.
    ///
    /// Formula: `min(max(limit * 4, 64), 256)`. This provides enough
    /// candidates for scoring and deduplication without retrieving
    /// unbounded rows from the estate.
    public let frontierK: Int
    /// Weights in effect for this plan.
    public let weights: RecallWeights

    /// Public memberwise initializer so callers above GeniusLocusKit (e.g.
    /// the AriaMcpKit packager wiring path) can construct synthetic plans
    /// without going through the Recall Director.
    public init(effectiveMode: GLKRecallMode, frontierK: Int, weights: RecallWeights) {
        self.effectiveMode = effectiveMode
        self.frontierK = frontierK
        self.weights = weights
    }
}
