import ContextDistillLib
import GeniusLocusKit

/// Process-local optional provider. The estate key prevents one estate's
/// activation from changing another estate's recall policy or scorer.
public actor RecallTokenScorerRegistry {
    public static let shared = RecallTokenScorerRegistry()
    private var scorers: [EstateHandle: any TokenScorer] = [:]
    public func activate(_ scorer: any TokenScorer, for estate: EstateHandle) {
        scorers[estate] = scorer
    }
    public func scorer(for estate: EstateHandle) -> (any TokenScorer)? {
        scorers[estate]
    }
    public func deactivate(for estate: EstateHandle) { scorers.removeValue(forKey: estate) }
}
