/// A serving per-item vector with an explicit coordinate identity. Span indices
/// share one space; unrelated whole-item slots and representations never do.
public struct CentroidVectorContribution: Sendable {
    public let itemID: String
    public let modelID: String
    public let modelVersion: String
    public let generation: Int64
    public let spaceID: String
    public let contentVersion: String?
    public let coefficients: [Float]
    public let vectorIndex: Int64
}
