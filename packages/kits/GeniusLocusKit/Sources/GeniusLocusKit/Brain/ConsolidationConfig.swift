
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

/// Tunables for one consolidation sweep. Every value traces to a ratified
/// spec knob; placeholders are the ratified placeholders (D2/D7/D9) and
/// are expected to be tuned from aged-estate distributions before GA.
public struct ConsolidationConfig: Sendable {
    /// D1/D2: capture-age gate — items younger than this never consolidate.
    public var minimumAgeSeconds: TimeInterval
    /// D1/D3: recall-quiet gate — items recalled within this window are
    /// "hot" and never consolidate. The clock derives from the existing
    /// recall-trace rows (RecallTraceItem target+recalledAt); the 30-day
    /// trace prune bounds the lookback, which is exactly the semantics the
    /// gate needs (absence of a trace row == not recently recalled).
    public var recallQuietSeconds: TimeInterval
    /// D4: Hamming ceiling for near-pair clustering. `nil` (the default)
    /// derives the ceiling per sweep from the measured pairwise distance
    /// distribution of the candidate pool sample — the spec forbids a
    /// blind a-priori radius, so the shipped
    /// default is the DERIVATION, not a number.
    public var hammingCeiling: Int?
    /// D5: minimum cluster size. Ratified at 3.
    public var minimumClusterSize: Int
    /// D7: clusters larger than this use the distillate-merge fallback
    /// instead of combining originals (cost grows with cluster size).
    public var largeClusterFallback: Int
    /// D8: vagueLevel cap. Ratified at 2 (one level of vague-of-vague).
    public var vagueLevelCap: UInt8
    /// D9: bounded sweep — at most this many pool candidates are examined per
    /// maintenance window; each sweep walks from the first page and never scans unboundedly.
    public var maxCandidatesPerSweep: Int
    /// Near-pair probe width per candidate (bounded fan-out into the
    /// Hamming index; components form from the union of probes).
    public var neighborProbeLimit: Int

    public init(
        minimumAgeSeconds: TimeInterval = 90 * 86_400,   // D2 placeholder X=90d
        recallQuietSeconds: TimeInterval = 30 * 86_400,  // D2 placeholder Y=30d
        hammingCeiling: Int? = nil,                      // D4: derive per sweep
        minimumClusterSize: Int = 3,                     // D5 ratified
        largeClusterFallback: Int = 20,                  // D7 placeholder
        vagueLevelCap: UInt8 = 2,                        // D8 ratified
        maxCandidatesPerSweep: Int = 500,                // D9 bound (placeholder)
        neighborProbeLimit: Int = 8
    ) {
        self.minimumAgeSeconds = minimumAgeSeconds
        self.recallQuietSeconds = recallQuietSeconds
        self.hammingCeiling = hammingCeiling
        self.minimumClusterSize = minimumClusterSize
        self.largeClusterFallback = largeClusterFallback
        self.vagueLevelCap = vagueLevelCap
        self.maxCandidatesPerSweep = maxCandidatesPerSweep
        self.neighborProbeLimit = neighborProbeLimit
    }
}
