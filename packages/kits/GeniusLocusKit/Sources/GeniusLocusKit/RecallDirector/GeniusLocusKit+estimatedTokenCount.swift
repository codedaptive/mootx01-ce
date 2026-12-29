// GeniusLocusKit+estimatedTokenCount.swift
//
// Part of the recall-hydration representation selector; HydrationRepresentation.swift's
// header describes it.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The library's token estimate for a rendering, so the per-hit token
    /// counts recall surfaces report equal the oracle's `distilled_tokens_est`
    /// for the same text.
    static func estimatedTokenCount(of text: String) -> Int64 {
        Int64(estimateTokens(text))
    }
}
