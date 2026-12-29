// ChunkerConfiguration.swift
//
// The chunking parameters `Chunker.chunk` reads.

/// Chunking parameters. Defaults match the substrate reference
/// (800-char target with 100-char overlap).
public struct ChunkerConfiguration: Sendable {
    public let targetChars: Int
    public let overlapChars: Int
    public let respectSentences: Bool

    public init(
        targetChars: Int = 800,
        overlapChars: Int = 100,
        respectSentences: Bool = true
    ) {
        self.targetChars = max(1, targetChars)
        self.overlapChars = max(0, min(overlapChars, targetChars - 1))
        self.respectSentences = respectSentences
    }
}
