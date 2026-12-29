/// A malformed serving-generation span row observed by a strict reader.
///
/// Generic span retrieval deliberately skips malformed rows so ordinary
/// recall remains available. Strict transcript rerank instead needs the
/// observation: it refuses the entire request rather than quietly scoring a
/// partial head.
public struct StrictSpanVectorMalformedRow: Sendable, Equatable {
    /// Drawer id from the stored row, which is necessarily one of the ids the
    /// strict snapshot requested.
    public let itemID: String
    /// Stored span index when the value has the expected integer shape.
    public let index: UInt32?

    public init(itemID: String, index: UInt32?) {
        self.itemID = itemID
        self.index = index
    }
}
