// HybridRecallEngine+ShingleSimilarity.swift
//
// The shingle similarity `HybridRecallEngine.rerank` (HybridRecallEngine.swift) uses for MMR.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

extension HybridRecallEngine {
    /// Deterministic Jaccard similarity over 3-character lowercase shingles.
    ///
    /// Delegates to `SubstrateML.ShingleSimilarity.similarity`, the
    /// substrate-owned kernel. Pure text math — no locale-sensitive
    /// transforms, no stemming, no tokeniser. Conformance-gated against shared
    /// vectors (CRC 0x8a5d8888, 32 cases). I-25: one implementation per substrate
    /// atomic; the substrate owns it.
    static func shingleSimilarity(_ a: String, _ b: String) -> Float {
        ShingleSimilarity.similarity(a, b)
    }
}
