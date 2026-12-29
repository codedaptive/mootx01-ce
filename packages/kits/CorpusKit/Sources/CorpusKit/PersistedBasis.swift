import Foundation

/// A persisted trained-basis row: the serialized blob plus the metadata that
/// keys and dates it.
public struct PersistedBasis: Sendable, Equatable {
    /// The provider modelID the basis was trained for.
    public let modelID: String
    /// The provider modelVersion the basis was trained for.
    public let modelVersion: String
    /// The serialized basis blob (all parts reassembled into one Data).
    public let basis: Data
    /// When the basis was last (re)trained (the `now` passed by the caller).
    public let trainedAt: Date
    /// How many chunks the basis was trained on (staleness anchor).
    public let trainedChunkCount: Int

    public init(modelID: String,
                modelVersion: String,
                basis: Data,
                trainedAt: Date,
                trainedChunkCount: Int) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.basis = basis
        self.trainedAt = trainedAt
        self.trainedChunkCount = trainedChunkCount
    }
}
