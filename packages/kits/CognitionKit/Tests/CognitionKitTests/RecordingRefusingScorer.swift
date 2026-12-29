// RecordingRefusingScorer.swift
//
// The TokenScorer double DistilledRecallTests' learned-entry-point test passes.

import ContextDistillLib
import Foundation
import EngramLib
import SubstrateML
@testable import CognitionKit

/// Recording `TokenScorer` double for the learned seam. It records each
/// `score` request, then refuses, so the recipe takes its documented
/// fallback. `countBudgetTokens` and `scoreLLMLingua` keep the protocol
/// defaults (nil), so the compressor counts words and reaches `score`.
actor RecordingRefusingScorer: TokenScorer {
    private(set) var requests: [TokenScoreRequest] = []

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        requests.append(request)
        throw ScorerRefusal()
    }
}
