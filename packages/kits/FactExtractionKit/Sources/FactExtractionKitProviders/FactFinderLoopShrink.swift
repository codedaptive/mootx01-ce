/// One peak's shrink: the spans it asked, in order, and the span it kept.
public struct FactFinderLoopShrink: Sendable, Equatable {
    public let kind: String
    public let window: Int
    public let asks: [FactFinderLoopAsk]
    public let result: FactFinderLoopAsk
    public init(kind: String, window: Int, asks: [FactFinderLoopAsk], result: FactFinderLoopAsk) {
        self.kind = kind; self.window = window; self.asks = asks; self.result = result
    }
}
