/// A span of words `[lo, hi)`.
public struct FactFinderLoopWindow: Sendable, Hashable {
    public let lo: Int
    public let hi: Int
    public init(lo: Int, hi: Int) { self.lo = lo; self.hi = hi }
}
