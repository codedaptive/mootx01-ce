import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

// EncodeCompletedInstantTests support: the fixed two-dimension span encoder and the Corpus queue installer.

struct EncodeInstantSpanEncoder: SpanEncoder {
    let spec = EncoderModelSpec(
        modelID: "encode-instant-w60", modelVersion: "1.0", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "encode-instant",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)

    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0] } }
}

extension CorpusContentEngine {
    func installEncodeInstantQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}
