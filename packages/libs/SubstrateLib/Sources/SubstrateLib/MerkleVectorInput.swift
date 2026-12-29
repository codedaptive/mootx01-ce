// MerkleVectorInput.swift
//
// The vector input `MerkleHash.leaf` serializes.

/// Lightweight vector input for the hash pipeline.
///
/// SubstrateLib cannot import SynapseKit (dependency inversion), so this
/// struct captures the fields needed to serialize vectors into the
/// canonical byte format used by `MerkleHash.leaf`. The caller (a kit that has
/// SynapseKit in scope) converts VectorPayload to MerkleVectorInput
/// before calling MerkleHash.leaf.
public struct MerkleVectorInput: Sendable {
    /// The embedding model identifier, used for sort ordering.
    public let modelID: String
    /// Multi-vector index (0 for single-vector models).
    public let vectorIndex: UInt32
    /// IEEE-754 float32 coefficients.
    public let floats: [Float]

    public init(modelID: String, vectorIndex: UInt32, floats: [Float]) {
        self.modelID = modelID
        self.vectorIndex = vectorIndex
        self.floats = floats
    }
}
