// NodeMotion.swift
//
// The diffusion node-layer motion lens.
//
// Diffusion is the time-axis peer of distillation; this is its bottom layer, the
// node. Structured exactly like the other temporal lenses here (Anticipation,
// Drift, AnomalyScan): a pure inner algorithm plus a `run(kit:handle:)` wrapper
// that reads the estate through GLK (NeuronKit depends on GeniusLocusKit). GLK
// owns the audit log + bridge (`kit.nodeAuditEntries`); NeuronKit owns the fold.
//
// • motion  — fold a node's {hlc, anchor} history with the node decay constant λ
//             into volatility + topic trajectory + reanchor.
// • anomaly — the HOT write-time read: classify that motion as churning /
//             reanchored (supersession-of-place) / stable.
//
// The decay weight exp(-λ·Δt_days) is the per-layer noise schedule: the node
// layer is HIGH frequency, so λ is LARGE. λ and the churn threshold are open
// ablation parameters. The folds are deterministic and conformance-gated.

import Foundation
import GeniusLocusKit
import SubstrateTypes

// MARK: - Results

/// The node-layer motion model for a single row.
public struct NodeMotion: Sendable, Equatable {
    public let rowID: UUID
    /// Decay-weighted recent-mutation mass: Σ exp(-λ · Δt_days) over distinct
    /// mutation moments. High ⇒ actively churning; ~0 ⇒ long quiescent.
    public let volatility: Double
    /// Count of distinct mutation moments (distinct HLCs) folded.
    public let eventCount: Int
    /// Physical time (ms since epoch) of the most recent event, or nil.
    public let lastEventPhysicalMs: Int64?
    /// Ordered UDC anchors the node has occupied — its topic trajectory.
    public let anchorTrajectory: [UInt64]

    /// The node's current (latest) UDC anchor, or nil when none recorded.
    public var currentAnchor: UInt64? { anchorTrajectory.last }
    /// True when the node reanchored — its topic crossed ≥2 distinct codes.
    public var reanchored: Bool { Set(anchorTrajectory).count > 1 }

    public init(
        rowID: UUID,
        volatility: Double,
        eventCount: Int,
        lastEventPhysicalMs: Int64?,
        anchorTrajectory: [UInt64]
    ) {
        self.rowID = rowID
        self.volatility = volatility
        self.eventCount = eventCount
        self.lastEventPhysicalMs = lastEventPhysicalMs
        self.anchorTrajectory = anchorTrajectory
    }
}
