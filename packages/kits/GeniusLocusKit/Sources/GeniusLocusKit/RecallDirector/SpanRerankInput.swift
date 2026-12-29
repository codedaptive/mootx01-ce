// SpanRerankInput.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// One head entry handed to the stage: the item and its 1-based lexical rank.
public struct SpanRerankInput: Sendable, Equatable {
    public let itemID: String
    public let bm25Rank: Int

    public init(itemID: String, bm25Rank: Int) {
        self.itemID = itemID
        self.bm25Rank = bm25Rank
    }
}
