import CorpusKit
import GeniusLocusKit

actor ForegroundArrivalSpanEncoder: SpanEncoder {
    nonisolated let spec = EncoderModelSpec(modelID: "foreground-w60", modelVersion: "1", dim: 4,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "foreground",
        windowWords: 60, overlapDivisor: 2, maxSpans: 40, maxSequence: 512)
    private let gate: ForegroundGate
    private(set) var calls = 0

    init(gate: ForegroundGate) { self.gate = gate }

    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        calls += 1
        if calls == 1 { gate.enter() }
        return spans.map { _ in [1, 0, 0, 0] }
    }
}
