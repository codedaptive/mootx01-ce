/// Everything one run of the loop produced, in the handover's orders.
public struct FactFinderLoopResult: Sendable, Equatable {
    public let words: [FactFinderLoopWord]
    public let firstWave: [FactFinderLoopWindow]
    public let peaks: [FactFinderLoopPeak]
    public let shrink: [FactFinderLoopShrink]
    public let blocks: [FactFinderLoopBlock]
    /// Left-out kind → its blocks' target sum, for the left-out kinds that
    /// have a block.
    public let leftOut: [String: Int]
    public let payloads: [FactFinderLoopPayload]
}
