// SpanRerankHit.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// One span hit: the item's best span under the active model and its cosine.
/// The span bounds and the span row's content version ride the returned
/// `RecallHit`, so the composer can render the evidence snippet (sheet §9,
/// `RecallHit.spanText()`) without re-deriving the spans, and a span stamped
/// for other content yields no text.
public struct SpanRerankHit: Sendable, Equatable, Codable {
    public let itemID: String
    public let bestSpanIndex: UInt32
    public let bestSpanStart: Int
    public let bestSpanEnd: Int
    public let cosine: Float
    /// The item's 1-based rank in the lexical head the stage read
    /// (`SpanRerankInput.bm25Rank`). The packager's lane-agreement margin
    /// compares this order with the span order.
    public let bm25Rank: Int
    /// The best span row's content version (`SpanRerankVector.contentVersion`),
    /// copied as stamped; empty when the row carried none.
    public let contentVersion: String

    public init(
        itemID: String, bestSpanIndex: UInt32, bestSpanStart: Int,
        bestSpanEnd: Int, cosine: Float, bm25Rank: Int, contentVersion: String = ""
    ) {
        self.itemID = itemID
        self.bestSpanIndex = bestSpanIndex
        self.bestSpanStart = bestSpanStart
        self.bestSpanEnd = bestSpanEnd
        self.cosine = cosine
        self.bm25Rank = bm25Rank
        self.contentVersion = contentVersion
    }
}
