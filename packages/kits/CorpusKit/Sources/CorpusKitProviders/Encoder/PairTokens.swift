// PairTokens.swift
//
// One tokenized (query, span) pair for a cross encoder, the output of
// `WordPieceTokenizer.tokenizePair`.

import Foundation

/// One tokenized (query, span) pair for a cross encoder.
///
/// `ids` and `tokenTypeIDs` have the same count; every position is a real
/// token (no padding here, the inference runtime pads to its own shape).
public struct PairTokens: Sendable, Equatable {
    /// `[CLS] q… [SEP] s… [SEP]`.
    public let ids: [Int32]
    /// `0` for `[CLS] q… [SEP]`, `1` for `s… [SEP]`.
    public let tokenTypeIDs: [Int32]

    /// Memberwise.
    public init(ids: [Int32], tokenTypeIDs: [Int32]) {
        self.ids = ids
        self.tokenTypeIDs = tokenTypeIDs
    }
}
