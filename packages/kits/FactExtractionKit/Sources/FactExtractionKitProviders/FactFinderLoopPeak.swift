/// A peak of one kind's first-wave scores; `window` indexes the first wave.
public struct FactFinderLoopPeak: Sendable, Equatable {
    public let kind: String
    public let window: Int
    public let score: Double
    public init(kind: String, window: Int, score: Double) { self.kind = kind; self.window = window; self.score = score }
}
