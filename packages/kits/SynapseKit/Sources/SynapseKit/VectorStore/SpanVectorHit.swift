/// One source's best eligible stored Arctic span. The source wins at most one
/// candidate slot even when it owns many windows.
public struct SpanVectorHit: Sendable, Equatable {
    public let sourceID: String
    public let spanIndex: UInt32
    public let startWord: Int
    public let endWord: Int
    public let contentVersion: String
    public let score: Float
    public let modelID: String
    public let generation: Int64
}
