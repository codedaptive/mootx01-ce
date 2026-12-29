/// A span `[lo, hi)` with the peak kind's score for it.
public struct FactFinderLoopAsk: Sendable, Equatable {
    public let lo: Int
    public let hi: Int
    public let score: Double
    public init(lo: Int, hi: Int, score: Double) { self.lo = lo; self.hi = hi; self.score = score }
}
