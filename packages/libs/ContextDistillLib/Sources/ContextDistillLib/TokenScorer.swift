// The learned token scorer a consumer supplies.

import Foundation

public protocol TokenScorer: Sendable {
    func countBudgetTokens(_ text: String) async throws -> Int?
    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult?
    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult
}
