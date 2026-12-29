// ScoredChunk.swift
//
// A chunk plus its fused retrieval score and per-lane subscores.

import Foundation

/// Identity of a chunk plus its retrieval score. Returned by
/// hybrid retrieval.
public struct ScoredChunk: Sendable, Equatable {
    public let chunk: Chunk
    public let score: Float
    public let vectorScore: Float?
    public let keywordScore: Float?

    public init(
        chunk: Chunk,
        score: Float,
        vectorScore: Float? = nil,
        keywordScore: Float? = nil
    ) {
        self.chunk = chunk
        self.score = score
        self.vectorScore = vectorScore
        self.keywordScore = keywordScore
    }
}
