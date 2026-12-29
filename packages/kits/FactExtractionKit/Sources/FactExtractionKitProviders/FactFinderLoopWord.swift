/// A word: Unicode-scalar offsets into the text, half-open.
public struct FactFinderLoopWord: Sendable, Equatable {
    public let start: Int
    public let end: Int
    public init(start: Int, end: Int) { self.start = start; self.end = end }
}
