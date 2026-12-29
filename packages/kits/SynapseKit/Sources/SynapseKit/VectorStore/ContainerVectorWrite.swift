/// One write of `VectorStore.writeContainerVectors`: publish a container's
/// mean under (span model, span generation, revision), or delete the vector
/// published under one.
public enum ContainerVectorWrite: Sendable, Equatable {
    case upsert(nodeID: String, spanModelID: String, spanGeneration: Int64, revision: String,
                modelVersion: String, coefficients: [Float])
    case delete(nodeID: String, spanModelID: String, spanGeneration: Int64, revision: String)
}
