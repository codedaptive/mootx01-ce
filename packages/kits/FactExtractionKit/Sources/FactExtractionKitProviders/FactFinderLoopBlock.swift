/// Merged shrink results of one kind: scalar offsets `[start, end)`, the
/// word range `[lo, hi)` and how many shrunk peaks it holds.
public struct FactFinderLoopBlock: Sendable, Equatable {
    public let kind: String
    public let start: Int
    public let end: Int
    public let lo: Int
    public let hi: Int
    public let targets: Int
    public init(kind: String, start: Int, end: Int, lo: Int, hi: Int, targets: Int) {
        self.kind = kind; self.start = start; self.end = end; self.lo = lo; self.hi = hi; self.targets = targets
    }
}
