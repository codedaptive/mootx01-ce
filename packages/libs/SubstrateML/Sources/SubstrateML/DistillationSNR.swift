// DistillationSNR.swift
//
// Part of distillation scoring; the overview is in DistillationScorer.swift.

import Foundation

/// Signal-to-noise ratio for a feature cluster, indicating distillation readiness.
/// Computed by computeSNR over all extracted features in a cluster.
public struct DistillationSNR: Sendable, Equatable {
    /// Ratio of structural signal to episodic noise. Distillation proceeds when snr >= 2.0.
    public let snr: Float32
    /// Total structural weight from structural-threshold-passing (recurring) features: Σ df(f) for f in V_thresh.
    public let structuralSignal: Float32
    /// Total noise energy from sub-threshold features: Σ df(f) for f not in V_thresh.
    public let episodicNoise: Float32
    /// True when snr >= 2.0 — the cluster is coherent enough to distill into a factoid.
    public let readyToDistill: Bool
}
