// Sources, a deadline-recording scorer and token spans for the determinism tests.

import Foundation
@testable import ContextDistillLib

/// A source the reference-expansion path compacts: a short first line, then twenty
/// copies of one 239-byte line. The short line is below the 100-scalar eligibility
/// floor, so only the repeated line becomes a DEFINE/REPEAT pair. The repeated line
/// starts with a letter, so no structural prefix (#, >, |, {, [, digit, indent)
/// excludes it. The expansion is 4,790 bytes: a 1,000-byte limit trips, and 8 MiB does not.
func repeatedLineSource() -> String {
    let line = String(repeating: "Handover note for the east store. ", count: 7) + "\n"
    return "Shift log\n" + String(repeating: line, count: 20)
}

/// One scoring call and the deadline it received.
struct DeadlineCall: Sendable, Equatable {
    let method: String
    let deadline: Date
}

/// Collects deadlines from every scoring call. An actor, so the recording scorer
/// is Sendable under Swift 6 strict concurrency.
actor DeadlineLog {
    private(set) var calls: [DeadlineCall] = []
    func record(_ method: String, _ deadline: Date) {
        calls.append(DeadlineCall(method: method, deadline: deadline))
    }
}

/// Declines the native path, so the generic `score` path runs for every block. It
/// returns a valid whitespace-token score covering every token, so the compressor
/// selects words instead of falling back.
struct DeadlineRecordingScorer: TokenScorer {
    let log: DeadlineLog

    func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? {
        await log.record("scoreLLMLingua", request.deadline)
        return nil
    }

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        await log.record("score", request.deadline)
        let spans = determinismTokenSpans(request.text)
        return TokenScoreResult(packageID: "deadline-test", tokenizerID: "whitespace-test-v1",
            recipeID: "deadline-test-v1", coveredSpans: spans,
            scores: spans.enumerated().map { TokenKeepScore(tokenIndex: $0.offset, span: $0.element, keepScore: 0.5) },
            truncated: false)
    }
}

/// Whitespace-separated token spans with half-open scalar and UTF-8 byte offsets.
func determinismTokenSpans(_ text: String) -> [EvidenceSpan] {
    let scalars = Array(text.unicodeScalars)
    var bytes = [0]
    for scalar in scalars { bytes.append(bytes[bytes.count - 1] + scalar.utf8.count) }
    var spans: [EvidenceSpan] = []
    var index = 0
    while index < scalars.count {
        if scalars[index].properties.isWhitespace { index += 1; continue }
        let start = index
        while index < scalars.count && !scalars[index].properties.isWhitespace { index += 1 }
        spans.append(EvidenceSpan(startScalar: start, endScalar: index,
            startUTF8Byte: bytes[start], endUTF8Byte: bytes[index]))
    }
    return spans
}
