import CorpusKit
import SynapseKit

public actor ScriptedSpanEncoder: SpanEncoder {
    public nonisolated let spec: EncoderModelSpec
    private let failure: EncoderError?
    private let placement: ComputePlacement?
    public private(set) var queries: [String] = []
    public private(set) var batches: [[String]] = []
    public private(set) var reattempts = 0

    public init(spec: EncoderModelSpec = .floor, failure: EncoderError? = nil,
                placement: ComputePlacement? = .on(.gpu)) {
        self.spec = spec
        self.failure = failure
        self.placement = placement
    }

    public func encodeQuery(_ text: String) async throws -> [Float] {
        queries.append(text)
        if let failure { throw failure }
        return [0.25, 0.75]
    }

    public func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        batches.append(spans)
        if let failure { throw failure }
        return spans.map { _ in [0.5, 0.5] }
    }

    public func computePlacement() async -> ComputePlacement? { placement }
    public func reattemptEngine() async { reattempts += 1 }
}
