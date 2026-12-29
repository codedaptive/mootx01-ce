// Scorer and per-case check for the learned-compression label vectors.

import Foundation
import Testing
import ContextDistillLib

/// Returns the case's spans and keep scores exactly as the vector states them: one score per span,
/// in order, with tokenIndex equal to the position.
struct LabelVectorScorer: TokenScorer {
    let packageID: String
    let tokenizerID: String
    let recipeID: String
    let spans: [EvidenceSpan]
    let keepScores: [Double]

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        TokenScoreResult(packageID: packageID, tokenizerID: tokenizerID, recipeID: recipeID,
            coveredSpans: spans,
            scores: spans.indices.map { index in
                TokenKeepScore(tokenIndex: index, span: spans[index], keepScore: keepScores[index])
            },
            truncated: false)
    }
}

/// Runs one vector case through `LearnedEvidenceCompressor.compress` and checks the result against
/// the file. Every expectation message starts with the case name, so a failure names its case.
func checkLabelVector(named name: String) async throws {
    let file = try loadLabelVectors()
    let vector = try #require(file.cases.first { $0.name == name })
    let strategy = try #require(compressionStrategy(named: file.request.strategy))
    let spans = try vector.scores.map { try labelEvidenceSpan($0.span) }
    let block = AttributedEvidenceBlock(sourceID: file.request.sourceID,
        sourceRevision: file.request.sourceRevision, text: vector.source,
        attribution: file.request.attribution)
    let request = CompressionRequest(blocks: [block], strategy: strategy,
        targetTokens: vector.targetTokens, tokenizerBudgetID: file.request.tokenizerBudgetID,
        workLimit: file.request.workLimit, retentionRate: file.request.retentionRate)
    let scorer = LabelVectorScorer(packageID: file.scorer.packageID,
        tokenizerID: file.scorer.tokenizerID, recipeID: file.scorer.recipeID,
        spans: spans, keepScores: vector.scores.map(\.keepScore))
    let result = await LearnedEvidenceCompressor.compress(request, scorer: scorer,
        now: Date(timeIntervalSince1970: 1_700_000_000), deterministic: { $0 })

    let expectedStatus = try compressionStatus(named: vector.expected.status, caseName: name)
    #expect(result.status == expectedStatus, "\(name): status")
    #expect((result.reason != nil) == vector.expected.reasonPresent, "\(name): reason presence")
    #expect(result.providerIdentity == file.scorer.packageID, "\(name): provider identity")
    #expect(result.blocks.count == 1, "\(name): block count")
    let rendered = try #require(result.blocks.first)
    // Scalar-strict on purpose: String == uses canonical equivalence and folds "\r\n" into
    // one Character, so it cannot tell a CRLF join from an LF join.
    #expect(Array(rendered.text.unicodeScalars) == Array(vector.expected.text.unicodeScalars),
        "\(name): text")
    let expectedSpans = try vector.expected.originalSpans.map { try labelEvidenceSpan($0) }
    #expect(rendered.originalSpans == expectedSpans, "\(name): original spans")
    #expect(result.retainedOriginalSpans[file.request.sourceID] == expectedSpans,
        "\(name): retained spans")
    #expect(result.actualTokens == vector.expected.actualTokens, "\(name): actual tokens")
}
