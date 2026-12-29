import CorpusKit

/// A span encoder that runs `duringEncode` inside each span encoding, so a
/// test can close (or close and reopen) the estate while the fact-vector
/// pass is suspended in its encode.
actor CloseDuringFactEncoding: SpanEncoder {
    nonisolated let spec: EncoderModelSpec = .floor
    private let duringEncode: @Sendable () async -> Void
    private(set) var calls = 0

    init(duringEncode: @escaping @Sendable () async -> Void) { self.duringEncode = duringEncode }
    func encodeQuery(_ text: String) async throws -> [Float] { [0.25, 0.75] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        calls += 1
        await duringEncode()
        return spans.map { _ in [0.5, 0.5] }
    }
}
