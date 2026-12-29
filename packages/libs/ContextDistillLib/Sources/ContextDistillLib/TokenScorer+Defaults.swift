// Default TokenScorer answers for scorers without budget counting or native LLMLingua scores.

import Foundation

public extension TokenScorer {
    func countBudgetTokens(_ text: String) async throws -> Int? { nil }
    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? { nil }
}
