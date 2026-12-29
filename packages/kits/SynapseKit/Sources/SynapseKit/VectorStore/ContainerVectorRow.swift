/// A kind-3 vector in the same vectors table as source and span rows.
public struct ContainerVectorRow: Sendable, Equatable {
    public let nodeID: String
    public let coefficients: [Float]
    public let score: Float
}
