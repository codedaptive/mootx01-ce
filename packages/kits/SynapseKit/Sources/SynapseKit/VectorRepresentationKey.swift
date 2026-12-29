import Foundation

/// One representation key: the identity of a stored vector representation,
/// independent of which items carry it.
public struct VectorRepresentationKey: Sendable, Hashable, Comparable {
    public let modelID: String
    public let modelVersion: String
    /// Lane position (0 = binary engram, 1 = dense float by CorpusKit
    /// convention).
    public let vectorIndex: Int

    public init(modelID: String, modelVersion: String, vectorIndex: Int) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.vectorIndex = vectorIndex
    }

    public static func < (lhs: VectorRepresentationKey, rhs: VectorRepresentationKey) -> Bool {
        if lhs.modelID != rhs.modelID { return lhs.modelID < rhs.modelID }
        if lhs.modelVersion != rhs.modelVersion { return lhs.modelVersion < rhs.modelVersion }
        return lhs.vectorIndex < rhs.vectorIndex
    }
}
