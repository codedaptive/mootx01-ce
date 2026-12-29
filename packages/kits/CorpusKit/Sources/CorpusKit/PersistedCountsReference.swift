// PersistedCountsReference.swift
// A reference-only counts record kept by CorpusProviderCountsStore.

import Foundation

/// A crash-durable, reference-only counts record. Ordinary rows are deltas
/// folded after the provider's persisted base counts snapshot. A short-lived
/// subsumed marker, the `flagSubsumed` bit of `flags`, closes the opposite side
/// of the publication boundary: content visible to a training snapshot before
/// its queue/direct admission commits is already represented by the replacement
/// base and must not be folded again when that delayed admission resumes.
/// Canonical text remains owned by the content source.
public struct PersistedCountsReference: Sendable, Equatable {
    public let modelID: String
    public let modelVersion: String
    public let contentID: String
    public let revision: Int64
    public let digest: String
    public let updatedAt: Date
    /// Boolean state as an Int64 bitmap; the assigned bits are listed in
    /// PersistedCountsReference+Flags.swift.
    public let flags: Int64
    /// Sorted SHA-256 digests of terms that were not present in the published
    /// provider generation. This is the complete identity-scoped growth
    /// contribution accumulated across revisions of this content ID. It carries
    /// no canonical text and is discarded at the next provider publication.
    public let growthTermDigests: [String]

    public init(
        modelID: String, modelVersion: String, contentID: String,
        revision: Int64, digest: String, updatedAt: Date,
        flags: Int64 = 0,
        growthTermDigests: [String] = []
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.contentID = contentID
        self.revision = revision
        self.digest = digest
        self.updatedAt = updatedAt
        self.flags = flags
        self.growthTermDigests = growthTermDigests.sorted()
    }
}
