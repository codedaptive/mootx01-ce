import CorpusKit
import Foundation
@testable import GeniusLocusKit

// FactVectorPassCensusTests support: the encoder that cancels the pass it serves from a chosen call on.

/// Encodes every call; from call `cancelFromCall` on it cancels the task it
/// runs in, so the page that call serves writes nothing and the pass throws at
/// the next page's cancellation check.
actor CancelFromCallEncoder: SpanEncoder {
    nonisolated let spec: EncoderModelSpec = .floor
    private let cancelFromCall: Int
    private var calls = 0

    init(cancelFromCall: Int) {
        self.cancelFromCall = cancelFromCall
    }

    func encodeQuery(_ text: String) async throws -> [Float] { [0.25, 0.75] }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        calls += 1
        if calls >= cancelFromCall { withUnsafeCurrentTask { $0?.cancel() } }
        return spans.map { _ in [0.5, 0.5] }
    }
}
