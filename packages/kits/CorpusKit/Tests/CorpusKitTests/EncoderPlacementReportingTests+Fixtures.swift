// EncoderPlacementReportingTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension EncoderPlacementReportingTests {
    struct DeadReasonInference: SpanInference, PairInference {
        let deadReason: String?
        var backend: String { "test" }
        func pooledBatch(_ texts: [String]) async throws -> [[Float]] { [] }
        func logits(query: String, spans: [String]) async throws -> [Float] { [] }
        func computePlacement() async -> ComputePlacement? { nil }
        func reattemptEngine() async {}
    }

    /// A seam that reports a placement and counts re-attempts.
    final class PlacedInference: SpanInference, @unchecked Sendable {
        let placement: ComputePlacement
        private let lock = NSLock()
        private var reattempts = 0
        init(_ placement: ComputePlacement) { self.placement = placement }
        func pooledBatch(_ texts: [String]) async throws -> [[Float]] { texts.map { _ in [1, 0, 0, 0] } }
        func computePlacement() async -> ComputePlacement? { placement }
        func reattemptEngine() async { lock.withLock { reattempts += 1 } }
        var reattemptCount: Int { lock.withLock { reattempts } }
    }

    static let spec = EncoderModelSpec(
        modelID: "placed", modelVersion: "1", dim: 4, queryPrefix: "", docPrefix: "", pooling: .cls,
        tokenizerHash: "", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 512)
}
