// SpanRerankVector.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// One stored span vector as the recall stage reads it. Generic ranking does
/// not read `contentVersion`; the stage copies the best span's onto its hit,
/// where `RecallHit.spanText()` requires it to match the hydrated drawer before
/// it cuts the span's text. Strict transcript recall requires the same match
/// before it reconstructs any source window.
public struct SpanRerankVector: Sendable, Equatable {
    /// Span index within the item (0-based, span order).
    public let index: UInt32
    /// The int8-quantised span vector (`dim` entries, sheet §4).
    public let int8: [Int8]
    /// The per-vector dequantisation scale (sheet §4: `max_i |v_i| / 127`).
    public let scale: Float
    /// First word of the span in the item's word list (inclusive).
    public let startWord: Int
    /// End word of the span (exclusive).
    public let endWord: Int
    /// The content version stamped by the span-encode duty.
    public let contentVersion: String

    public init(
        index: UInt32, int8: [Int8], scale: Float, startWord: Int, endWord: Int,
        contentVersion: String = ""
    ) {
        self.index = index
        self.int8 = int8
        self.scale = scale
        self.startWord = startWord
        self.endWord = endWord
        self.contentVersion = contentVersion
    }
}
