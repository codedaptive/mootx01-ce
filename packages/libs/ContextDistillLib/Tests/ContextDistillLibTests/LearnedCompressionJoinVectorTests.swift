import Foundation
import Testing
import ContextDistillLib

// Shared join vectors for learned-evidence compression, read from Vectors/learned-compression-join.json.
// The join rule these expectations encode: adjacent kept words keep the source text between them;
// non-adjacent kept words are separated by " … ", or by "\n…\n" when the source gap between them
// contains U+000A; text before the first and after the last kept word is dropped.
// The vector file is hand-written, because no learned-compression Python oracle exists.

@Suite("Learned compression join vectors")
struct LearnedCompressionJoinVectorTests {
    @Test func vectorFileLoadsWithOneEntryPerCase() throws {
        let file = try loadJoinVectors()
        #expect(file.spanLayout == "[startScalar, endScalar, startUTF8Byte, endUTF8Byte]")
        #expect(file.request.strategy == "learnedRequired")
        #expect(!file.cases.isEmpty)
        #expect(file.cases.map(\.name) == joinCaseNames)
        #expect(Set(file.cases.map(\.name)).count == file.cases.count)
    }

    @Test(arguments: joinCaseNames)
    func compressionJoinMatchesVector(_ name: String) async throws {
        let file = try loadJoinVectors()
        let vector = try #require(file.cases.first { $0.name == name })
        let strategy = try #require(compressionStrategy(named: file.request.strategy))
        let spans = try vector.scores.map { try joinEvidenceSpan($0.span) }
        let block = AttributedEvidenceBlock(sourceID: file.request.sourceID,
            sourceRevision: file.request.sourceRevision, text: vector.source,
            attribution: file.request.attribution)
        let request = CompressionRequest(blocks: [block], strategy: strategy,
            targetTokens: vector.targetTokens, tokenizerBudgetID: file.request.tokenizerBudgetID,
            workLimit: file.request.workLimit, retentionRate: file.request.retentionRate)
        let scorer = JoinVectorScorer(packageID: file.scorer.packageID,
            tokenizerID: file.scorer.tokenizerID, recipeID: file.scorer.recipeID,
            spans: spans, keepScores: vector.scores.map(\.keepScore))
        let result = await LearnedEvidenceCompressor.compress(request, scorer: scorer,
            now: Date(timeIntervalSince1970: 1_700_000_000), deterministic: { $0 })

        #expect(result.status.rawValue == vector.expected.status)
        #expect(result.reason == nil)
        #expect(result.providerIdentity == file.scorer.packageID)
        #expect(result.blocks.count == 1)
        let rendered = try #require(result.blocks.first)
        // Scalar-strict on purpose: String == uses canonical equivalence and folds "\r\n" into
        // one Character, so it cannot tell a CRLF join from an LF join.
        #expect(Array(rendered.text.unicodeScalars) == Array(vector.expected.text.unicodeScalars))
        let expectedSpans = try vector.expected.originalSpans.map { try joinEvidenceSpan($0) }
        #expect(rendered.originalSpans == expectedSpans)
        #expect(result.retainedOriginalSpans[file.request.sourceID] == expectedSpans)
        #expect(result.actualTokens == vector.expected.actualTokens)
    }
}
