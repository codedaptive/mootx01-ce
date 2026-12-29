// Vector file model, loader, scorer and conversions for the learned-compression join vectors.

import Foundation
import Testing
import ContextDistillLib

/// The vector file's top-level shape. Only the fields the suite reads are modelled. The JSON keys
/// match the Swift property names, so no CodingKeys are needed.
struct JoinVectorFile: Decodable {
    let description: String
    let request: Request
    let scorer: Scorer
    let spanLayout: String
    let cases: [JoinCase]

    struct Request: Decodable {
        let sourceID: String
        let sourceRevision: String
        let attribution: String
        let strategy: String
        let tokenizerBudgetID: String
        let workLimit: Int
        let retentionRate: Double
    }

    struct Scorer: Decodable {
        let packageID: String
        let tokenizerID: String
        let recipeID: String
        let contract: String
    }

    struct JoinCase: Decodable {
        let name: String
        let source: String
        let scores: [Score]
        let targetTokens: Int
        let expected: Expected
    }

    struct Score: Decodable {
        /// [startScalar, endScalar, startUTF8Byte, endUTF8Byte]
        let span: [Int]
        let keepScore: Double
    }

    struct Expected: Decodable {
        let text: String
        let originalSpans: [[Int]]
        let status: String
        let actualTokens: Int
    }
}

enum JoinVectorError: Error {
    case missingResource
    case malformedSpan([Int])
}

func loadJoinVectors() throws -> JoinVectorFile {
    guard let url = Bundle.module.url(forResource: "learned-compression-join",
        withExtension: "json", subdirectory: "Vectors") else { throw JoinVectorError.missingResource }
    return try JSONDecoder().decode(JoinVectorFile.self, from: Data(contentsOf: url))
}

/// Case names in file order, used as the parameter list of the join test. The list is empty if
/// the file cannot be read. `vectorFileLoadsWithOneEntryPerCase` fails in that case, so an empty
/// list cannot pass silently.
let joinCaseNames: [String] = (try? loadJoinVectors())?.cases.map(\.name) ?? []

/// Vector spans are [startScalar, endScalar, startUTF8Byte, endUTF8Byte]; the byte offsets are
/// UTF-8 offsets into the unmodified source.
func joinEvidenceSpan(_ values: [Int]) throws -> EvidenceSpan {
    guard values.count == 4 else { throw JoinVectorError.malformedSpan(values) }
    return EvidenceSpan(startScalar: values[0], endScalar: values[1],
        startUTF8Byte: values[2], endUTF8Byte: values[3])
}

func compressionStrategy(named name: String) -> CompressionStrategy? {
    switch name {
    case "learnedRequired": .learnedRequired
    case "learnedPreferred": .learnedPreferred
    case "deterministic": .deterministic
    default: nil
    }
}

/// Returns the case's spans and keep scores exactly as the vector states them: one score per span,
/// in order, with tokenIndex equal to the position.
struct JoinVectorScorer: TokenScorer {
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
