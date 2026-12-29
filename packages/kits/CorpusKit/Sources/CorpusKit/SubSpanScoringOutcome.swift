// SubSpanScoringOutcome.swift
//
// The result of one sub-span scoring call (`SubSpanScoring.score`).

import Foundation

/// The result of one scoring call.
public struct SubSpanScoringOutcome: Sendable, Equatable {
    /// Max-cosine ∈ [0,1] per candidate the call embedded at least one window
    /// for. Missing keys implicitly score 0.0.
    public var scores: [CorpusContentID: Float]
    /// True when the aggregate window budget stopped the call before every
    /// window of every candidate was embedded. The per-record byte cap alone
    /// does not set it: the cap is a constant of the measure, the aggregate
    /// budget is a truncation of the candidate set.
    public var truncated: Bool
    /// The candidates the aggregate budget left without a single embedded
    /// window, in the caller's order. Their dense column stays at its stored
    /// value; the recall explainer names them.
    public var unscoredIDs: [CorpusContentID]
    /// Sub-span `embedFloat` calls the call made.
    public var windowsEmbedded: Int

    public init(
        scores: [CorpusContentID: Float] = [:],
        truncated: Bool = false,
        unscoredIDs: [CorpusContentID] = [],
        windowsEmbedded: Int = 0
    ) {
        self.scores = scores
        self.truncated = truncated
        self.unscoredIDs = unscoredIDs
        self.windowsEmbedded = windowsEmbedded
    }

    /// No candidate scored, nothing truncated: the empty-input and opt-out result.
    public static let empty = SubSpanScoringOutcome()
}
