/// One extractor input: blocks of one kind, their texts joined by
/// `FactFinderLoop.joiner`, its rendered-prompt token count and target sum.
/// The two flags live in one bitmap (bit 0 oversize, bit 1 over targets).
public struct FactFinderLoopPayload: Sendable, Equatable {
    public let kind: String
    /// The blocks' word ranges.
    public let pieces: [FactFinderLoopWindow]
    public let text: String
    public let inputTokens: Int
    public let targets: Int
    private let flags: Int64
    private static let oversizeBit: Int64 = 1 << 0
    private static let overTargetsBit: Int64 = 1 << 1

    /// Its input tokens exceed the payload budget (S-108).
    public var oversize: Bool { flags & Self.oversizeBit != 0 }
    /// Its targets exceed N (S-110).
    public var overTargets: Bool { flags & Self.overTargetsBit != 0 }
    var flagged: Bool { flags != 0 }

    init(kind: String, pieces: [FactFinderLoopWindow], text: String, inputTokens: Int, targets: Int,
         oversize: Bool, overTargets: Bool) {
        self.kind = kind; self.pieces = pieces; self.text = text; self.inputTokens = inputTokens; self.targets = targets
        flags = (oversize ? Self.oversizeBit : 0) | (overTargets ? Self.overTargetsBit : 0)
    }
}
