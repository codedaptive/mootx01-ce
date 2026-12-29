// Token scorers and shared values for the learned-compression tests.

import Foundation
import Testing
@testable import ContextDistillLib

let compressionTestNow = Date(timeIntervalSince1970: 1_700_000_000)

enum ScorerError: Error, Sendable { case unavailable }

enum ScorerBehavior: Sendable, Equatable {
    case protectedTokens, duplicateIndex, nonFiniteScore, failure
    /// The native (LLMLingua) path throws.
    case nativeFailure
    /// The native path returns a word the projection rejects (a zero cl100k budget count).
    case nativeProjectionFailure
}

struct FixtureTokenScorer: TokenScorer {
    let behavior: ScorerBehavior

    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? {
        switch behavior {
        case .nativeFailure: throw ScorerError.unavailable
        case .nativeProjectionFailure:
            let span = EvidenceSpan(startScalar: 0, endScalar: 1, startUTF8Byte: 0, endUTF8Byte: 1)
            return LLMLinguaScoreResult(packageID: "test-package", tokenizerID: "cl100k_base", family: .wordPiece,
                words: [LLMLinguaWordScore(span: span, text: "x", keepScore: 0.5, chunkIndex: 0, budgetTokenCount: 0)])
        default: return nil
        }
    }

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        if behavior == .failure { throw ScorerError.unavailable }
        let spans = whitespaceTokenSpans(request.text)
        var scores = spans.enumerated().map { index, span in
            TokenKeepScore(tokenIndex: index, span: span,
                keepScore: request.protectedSpans.contains(where: { overlaps($0, span) }) ? 0.95 : 0.1)
        }
        if behavior == .duplicateIndex, scores.count > 1 { scores[1] = .init(tokenIndex: 0, span: scores[1].span, keepScore: scores[1].keepScore) }
        if behavior == .nonFiniteScore, !scores.isEmpty { scores[0] = .init(tokenIndex: 0, span: scores[0].span, keepScore: .nan) }
        return TokenScoreResult(packageID: "test-package", tokenizerID: "whitespace-test-v1",
            recipeID: "test-token-score-v1", coveredSpans: scores.map(\.span),
            scores: scores, truncated: false)
    }
}

/// R-282: every provider-failure fallback reports `learned provider failed: <detail>`. The detail
/// is the platform's error text, so only the prefix and a non-empty detail are checked.
func expectFixedReasonPrefix(_ reason: String?) {
    let prefix = "learned provider failed: "
    let detail = reason.flatMap { $0.hasPrefix(prefix) ? String($0.dropFirst(prefix.count)) : nil }
    #expect(detail?.isEmpty == false, "reason was \(String(describing: reason))")
}

// The 1.0 scores stand in for provider force/digit overrides; score() fails, so a compressed result can only come from the native path.
struct NativeProfileScorer: TokenScorer {
    func countBudgetTokens(_ text: String) async throws -> Int? {
        whitespaceTokenSpans(text).count
    }

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        throw ScorerError.unavailable
    }

    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? {
        let scores = [0.05, 0.06, 1.0, 1.0, 0.09, 1.0, 1.0, 1.0, 0.13, 1.0, 0.15,
                      0.16, 1.0, 1.0, 0.19, 0.20, 0.21, 0.22, 0.23, 0.24, 1.0, 0.26]
        let spans = whitespaceTokenSpans(request.text)
        let words = request.text.split(whereSeparator: { $0.isWhitespace }).map(String.init)
        return .init(packageID: "test-native-profile", tokenizerID: "cl100k_base", family: .wordPiece,
            words: spans.indices.map { .init(span: spans[$0], text: words[$0], keepScore: scores[$0],
                chunkIndex: 0, budgetTokenCount: 1) })
    }
}

struct NativeBudgetScorer: TokenScorer {
    func countBudgetTokens(_ text: String) async throws -> Int? { text == "a b" ? 20 : 1 }
    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult { throw ScorerError.unavailable }
    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? {
        let spans = whitespaceTokenSpans(request.text)
        return .init(packageID: "native", tokenizerID: "cl100k_base", family: .wordPiece,
            words: [LLMLinguaWordScore(span: spans[0], text: "a", keepScore: 0.1, chunkIndex: 0, budgetTokenCount: 1),
                    LLMLinguaWordScore(span: spans[1], text: "b", keepScore: 0.9, chunkIndex: 0, budgetTokenCount: 1)])
    }
}
