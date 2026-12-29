// NeuronKit+ShingleSimilarity.swift
//
// The shingle similarity of `HybridRecallEngine` (HybridRecallEngine.swift) on the NeuronKit namespace.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

extension NeuronKit {
    /// Deterministic Jaccard similarity over 3-character lowercase shingles,
    /// surfaced on the NeuronKit namespace. Delegates through
    /// `HybridRecallEngine.shingleSimilarity` → `SubstrateML.ShingleSimilarity`.
    /// Pure text math; bit-identical across ports on shared conformance vectors.
    public static func shingleSimilarity(_ a: String, _ b: String) -> Float {
        HybridRecallEngine.shingleSimilarity(a, b)
    }
}
