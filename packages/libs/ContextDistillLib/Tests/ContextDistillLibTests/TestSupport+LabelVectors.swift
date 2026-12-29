// Vector file model, loader and conversions for the learned-compression label vectors.

import Foundation
import Testing
import ContextDistillLib

/// The vector file's top-level shape. Only the fields the suite reads are modelled. The JSON keys
/// match the Swift property names, so no CodingKeys are needed.
struct LabelVectorFile: Decodable {
    let description: String
    let request: Request
    let scorer: Scorer
    let spanLayout: String
    let cases: [LabelCase]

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

    struct LabelCase: Decodable {
        let name: String
        /// "speakerLabel" cases are read by the label test; "scoreTie" cases by the tie test.
        let rule: String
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
        /// Whether the result carries a reason. A budget-unmet result does; a compressed one does not.
        let reasonPresent: Bool
    }
}

enum LabelVectorError: Error {
    case missingResource
    case malformedSpan([Int])
    case unknownStatus(caseName: String, status: String)
}

func loadLabelVectors() throws -> LabelVectorFile {
    guard let url = Bundle.module.url(forResource: "learned-compression-labels",
        withExtension: "json", subdirectory: "Vectors") else { throw LabelVectorError.missingResource }
    return try JSONDecoder().decode(LabelVectorFile.self, from: Data(contentsOf: url))
}

/// Case names for one rule, in file order, used as the parameter list of the matching test. The list
/// is empty if the file cannot be read; `labelVectorFileLoadsWithOneEntryPerCase` fails in that case,
/// so an empty list cannot pass silently.
let speakerLabelCaseNames: [String] =
    (try? loadLabelVectors())?.cases.filter { $0.rule == "speakerLabel" }.map(\.name) ?? []

let scoreTieCaseNames: [String] =
    (try? loadLabelVectors())?.cases.filter { $0.rule == "scoreTie" }.map(\.name) ?? []

/// Vector spans are [startScalar, endScalar, startUTF8Byte, endUTF8Byte]; the byte offsets are
/// UTF-8 offsets into the unmodified source.
func labelEvidenceSpan(_ values: [Int]) throws -> EvidenceSpan {
    guard values.count == 4 else { throw LabelVectorError.malformedSpan(values) }
    return EvidenceSpan(startScalar: values[0], endScalar: values[1],
        startUTF8Byte: values[2], endUTF8Byte: values[3])
}

/// Maps the vector file's status name to the typed `CompressionStatus`. The file stores the Swift
/// case name, not the raw value, because `budgetUnmet` raw-values to `budget_unmet`; comparing raw
/// strings would fail that one case on spelling alone. An unknown name fails the case by name.
func compressionStatus(named name: String, caseName: String) throws -> CompressionStatus {
    switch name {
    case "compressed": return .compressed
    case "unchanged": return .unchanged
    case "compressionSkipped": return .compressionSkipped
    case "budgetUnmet": return .budgetUnmet
    case "unavailable": return .unavailable
    default: throw LabelVectorError.unknownStatus(caseName: caseName, status: name)
    }
}
