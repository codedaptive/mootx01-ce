/// One span row read back through `VectorStore.spanVectors`. Same fields as
/// `SpanVectorInput`; a distinct type so the write shape and the read shape
/// can diverge later without an API break.
public struct SpanVectorRow: Sendable, Equatable {
    public let index: UInt32
    public let int8: [Int8]
    public let scale: Float
    public let startWord: Int
    public let endWord: Int
    public let contentVersion: String

    public init(index: UInt32, int8: [Int8], scale: Float,
                startWord: Int, endWord: Int, contentVersion: String) {
        self.index = index
        self.int8 = int8
        self.scale = scale
        self.startWord = startWord
        self.endWord = endWord
        self.contentVersion = contentVersion
    }
}
