// Evidence fixtures, deterministic fallbacks and span helpers for the learned-compression tests.

import Foundation
import Testing
@testable import ContextDistillLib

struct ProtectedEvidenceFixture: Decodable {
    let caseID: String
    let sourceID: String
    let sourceRevision: String
    let text: String
    let attribution: String
    let protectedText: [String]

    enum CodingKeys: String, CodingKey {
        case caseID = "case_id"
        case sourceID = "source_id"
        case sourceRevision = "source_revision"
        case text, attribution
        case protectedText = "protected_text"
    }
}

func deterministicBlock(_ block: AttributedEvidenceBlock) -> AttributedEvidenceBlock {
    let representation = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)).distill(.init(original: block.text), converter: .intentSpanV23Attributed)
    return .init(sourceID: block.sourceID, sourceRevision: block.sourceRevision,
        text: representation.aiText, originalSpans: block.originalSpans,
        attribution: block.attribution, protectedSpans: block.protectedSpans)
}

func markedDeterministicBlock(_ block: AttributedEvidenceBlock) -> AttributedEvidenceBlock {
    .init(sourceID: block.sourceID, sourceRevision: block.sourceRevision,
        text: "deterministic fallback", attribution: block.attribution,
        protectedSpans: block.protectedSpans)
}

func whitespaceTokenSpans(_ text: String) -> [EvidenceSpan] {
    let scalars = Array(text.unicodeScalars)
    var bytes = [0]
    for scalar in scalars { bytes.append(bytes.last! + String(scalar).utf8.count) }
    var spans: [EvidenceSpan] = []
    var index = 0
    while index < scalars.count {
        if CharacterSet.whitespacesAndNewlines.contains(scalars[index]) { index += 1; continue }
        let start = index
        while index < scalars.count && !CharacterSet.whitespacesAndNewlines.contains(scalars[index]) { index += 1 }
        spans.append(.init(startScalar: start, endScalar: index,
            startUTF8Byte: bytes[start], endUTF8Byte: bytes[index]))
    }
    return spans
}

func span(_ text: String, matching needle: String) -> EvidenceSpan? {
    guard let range = text.range(of: needle) else { return nil }
    let prefix = String(text[..<range.lowerBound])
    return .init(startScalar: prefix.unicodeScalars.count,
        endScalar: prefix.unicodeScalars.count + needle.unicodeScalars.count,
        startUTF8Byte: prefix.utf8.count, endUTF8Byte: prefix.utf8.count + needle.utf8.count)
}

func utf8Offset(in text: String, scalarOffset: Int) -> Int {
    String(String.UnicodeScalarView(Array(text.unicodeScalars).prefix(scalarOffset))).utf8.count
}

func overlaps(_ lhs: EvidenceSpan, _ rhs: EvidenceSpan) -> Bool {
    lhs.startScalar < rhs.endScalar && rhs.startScalar < lhs.endScalar
}

extension LearnedEvidenceCompressionTests {
    func fixture() throws -> ProtectedEvidenceFixture {
        let name = "protected-evidence.json"
        var current = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        while current.path != "/" {
            let candidate = current.appendingPathComponent("packages/kits/GeniusLocusKit/Tests/Fixtures/adr032033/\(name)")
            if FileManager.default.fileExists(atPath: candidate.path) {
                return try JSONDecoder().decode(ProtectedEvidenceFixture.self, from: Data(contentsOf: candidate))
            }
            current = current.deletingLastPathComponent()
        }
        throw CocoaError(.fileNoSuchFile)
    }

    func evidenceBlock(_ value: ProtectedEvidenceFixture) throws -> AttributedEvidenceBlock {
        let all = span(value.text, matching: value.text)!
        let protected = try value.protectedText.map { text -> EvidenceSpan in
            guard let match = span(value.text, matching: text) else { throw CocoaError(.coderReadCorrupt) }
            return match
        }
        return .init(sourceID: value.sourceID, sourceRevision: value.sourceRevision,
            text: value.text, originalSpans: [all], attribution: value.attribution,
            protectedSpans: protected)
    }

    func request(_ block: AttributedEvidenceBlock, strategy: CompressionStrategy,
                 targetTokens: Int, preservation: PreservationPolicy = .bounded) -> CompressionRequest {
        .init(blocks: [block], strategy: strategy, targetTokens: targetTokens,
            tokenizerBudgetID: "whitespace-test-v1", workLimit: 100, preservationPolicy: preservation)
    }
}

extension MicrosoftSelectionTests {
    func output(_ source: String, weights: [Int], scores: [Double], chunks: [Int], family: LLMLinguaTokenizerFamily = .wordPiece) -> LLMLinguaScoreResult {
        let spans = whitespaceTokenSpans(source)
        let words = source.split(separator: " ").map(String.init)
        return .init(packageID: "reference", tokenizerID: "cl100k_base", family: family,
            words: spans.indices.map { .init(span: spans[$0], text: words[$0], keepScore: scores[$0], chunkIndex: chunks[$0], budgetTokenCount: weights[$0]) })
    }
}
