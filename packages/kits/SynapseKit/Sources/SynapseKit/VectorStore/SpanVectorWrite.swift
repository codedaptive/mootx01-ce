/// One item's complete span set for `VectorStore.writeSpanVectors(_:filedAt:)`.
public struct SpanVectorWrite: Sendable, Equatable {
    public let itemID: String
    public let modelID: String
    public let modelVersion: String
    public let spans: [SpanVectorInput]
    public init(itemID: String, modelID: String, modelVersion: String, spans: [SpanVectorInput]) {
        self.itemID = itemID; self.modelID = modelID; self.modelVersion = modelVersion; self.spans = spans
    }
}
