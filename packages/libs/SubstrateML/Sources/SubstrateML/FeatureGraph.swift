// FeatureGraph.swift
//
// Part of distillation scoring; the overview is in DistillationScorer.swift.

import Foundation

/// PMI-based feature coherence graph over the set of structural-threshold-passing features.
/// Edges exist between feature pairs whose PMI > 0 (co-occur more than chance).
public struct FeatureGraph: Sendable {
    /// Threshold-passing features (V_thresh), indexed to match pmiMatrix positions.
    public let nodes: [ExtractedFeature]
    /// Symmetric PMI matrix; diagonal is 0. pmiMatrix[j][k] = PMI(f_j, f_k).
    /// Values are -Float32.infinity when joint probability is zero.
    public let pmiMatrix: [[Float32]]
    /// Connected components of the positive-PMI subgraph, each as an index list into nodes.
    /// Sorted by total weighted docFrequency descending (max-weight component first).
    public let components: [[Int]]
}
