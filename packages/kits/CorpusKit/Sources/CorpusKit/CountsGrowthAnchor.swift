// CountsGrowthAnchor.swift
// The growth anchors CorpusProviderCountsStore reads for a provider key.

/// The growth anchors for a provider key — read without deserializing the blob.
public struct CountsGrowthAnchor: Sendable, Equatable {
    public let documentCount: Int
    public let vocabSize: Int
}
