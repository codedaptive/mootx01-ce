// DistillationOutput.swift
//
// Part of the five-stage distillation pipeline; the overview is in DistillationPipeline.swift.

import Foundation
import SubstrateTypes
import ContextDistillLib

/// Output from the five-stage distillation pipeline.
public struct DistillationOutput: Sendable {
    /// Complete content rendered in source order by ContextDistillLib.
    /// Empty when rendering is explicitly disabled for fingerprint-only work.
    public let distilledText: String
    /// Confidence score conf(F*) ∈ [0, 1].
    public let confidence: Float32
    /// True when conf ∈ [0.4, 0.7): signal to inject with additional provenance.
    public let uncertain: Bool
    /// Cluster SNR at distillation time.
    public let snr: Float32
    /// DeltaType if a delta feature was the dominant contributor; nil for static clusters.
    public let deltaType: DeltaType?
    /// True when a factoid was successfully produced (conf >= 0.4 and SNR gate passed).
    public let succeeded: Bool
    /// Human-readable reason for failure when succeeded == false.
    public let failureReason: String?
    /// Structural fingerprint for the distilled tier's SynapseKit lane.
    /// OR-reduce of featureHash(f.value) for each feature f in F*.
    /// Stored in SynapseKit under modelID = "distillation-features-v1".
    /// No embedding model inference — pure Hamming arithmetic.
    public let featureFingerprint: Fingerprint256
}
