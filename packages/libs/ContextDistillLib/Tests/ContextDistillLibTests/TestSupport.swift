// Shared fixtures and small renderers for the ContextDistillLib unit tests; topic fixtures are in TestSupport+<Topic>.swift.

import Foundation
@testable import ContextDistillLib

let completeTestLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

func scalarCount(_ text: String) -> Int { text.unicodeScalars.count }

struct ReferenceExpansionVector: Decodable {
    let definition_bytes: Int
    let repeat_count: Int
    let error_code: String
    let error_message: String
    let max_bytes: Int
    let max_ratio: Int
}

/// Renders each atom as `start-end:kind` so an expectation reads as one line.
func spanLabels(_ atoms: [IntentAtom]) -> [String] {
    atoms.map { "\($0.start)-\($0.end):\($0.kind)" }
}

/// Renders each speaker turn as `start-end/firstLineEnd/bodyStart:speaker`, so one
/// expectation pins every field of the turn.
func turnLabels(_ turns: [SpeakerTurn]) -> [String] {
    turns.map { "\($0.start)-\($0.end)/\($0.firstLineEnd)/\($0.bodyStart):\($0.speaker)" }
}

/// Converts scanner results to `[start, end]` pairs so that expectations compare with `==`.
func scannerSpans(_ results: [MatchResult]) -> [[Int]] {
    results.map { [$0.start, $0.end] }
}

func distillV23(_ source: String) -> DistilledRepresentation {
    ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
        .distill(DistillationInput(original: source), converter: .intentSpanV23Attributed)
}
