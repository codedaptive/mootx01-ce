// NodeMotionLens.swift
//
// The node-layer diffusion lens over `NodeMotion` (NodeMotion.swift): its constants and pure cores.

import Foundation
import GeniusLocusKit
import SubstrateTypes

// MARK: - The lens

/// The node-layer diffusion lens: pure folds + the estate-reading `run`/`anomaly`.
public enum NodeMotionLens {

    /// Informed-prior node decay constant, per DAY (fast layer). Subject to ablation.
    public static let defaultNodeLambda: Double = 0.5

    /// Volatility at/above which a node is "churning". Subject to ablation.
    public static let defaultChurnThreshold: Double = 3.0

    /// Milliseconds in one day — the Δt unit for the decay.
    private static let msPerDay: Double = 86_400_000.0

    // MARK: Pure cores (deterministic, conformance-gated)

    /// Fold a node's HLC-ordered audit entries into its motion model.
    /// Deterministic over (entries, now, λ). Pass `now`; never read the clock here.
    public static func fold(
        entries: [UnifiedAuditEntry],
        rowID: UUID,
        now: Date,
        lambdaPerDay: Double
    ) -> NodeMotion {
        // The packed-HLC layout truncates `physicalTime` to the low 40 bits of
        // epoch-ms, so HLC.physicalTime is `epoch_ms & (2^40 − 1)`, NOT the full
        // wall clock. Align `now` to that same 40-bit domain (and wrap the diff)
        // — otherwise the untruncated wall clock dwarfs the truncated physical and
        // every age reads as millennia, collapsing volatility to 0. The 2^40-ms
        // window is ~34 years, so a genuine wrap is a non-issue at these scales.
        let physicalMask: Int64 = (1 << 40) - 1
        let nowMs = EpochMillis.from(now) & physicalMask

        // One drawer write emits several field entries sharing one HLC; volatility
        // counts MUTATION MOMENTS, so fold over distinct HLCs. The dedup key is
        // the FULL HLC identity (physical, logical, node) — not the physical
        // millisecond alone. Two mutations in the same millisecond (bulk import,
        // bursty writes) are distinct HLCs differing only in logicalCount and must
        // each contribute one volatility tick / event count; keying on physical
        // alone would merge same-ms events. The key uses the RAW
        // (untruncated) physicalTime for identity; the 40-bit mask is only for
        // the age math.
        struct HLCKey: Hashable {
            let physical: Int64
            let logical: Int32
            let node: Int32
        }
        var seenHLC = Set<HLCKey>()
        var volatility = 0.0
        var eventCount = 0
        var lastMs: Int64? = nil
        var trajectory: [UInt64] = []

        for entry in entries where entry.rowID == rowID {
            let physical = entry.hlc.physicalTime & physicalMask
            if seenHLC.insert(HLCKey(
                physical: entry.hlc.physicalTime,
                logical: entry.hlc.logicalCount,
                node: entry.hlc.nodeID
            )).inserted {
                var dtMs = nowMs - physical
                if dtMs < 0 { dtMs += physicalMask + 1 }  // 40-bit wrap
                let ageDays = Double(dtMs) / msPerDay
                volatility += exp(-lambdaPerDay * ageDays)
                eventCount += 1
                if lastMs == nil || physical > lastMs! { lastMs = physical }
            }
            if entry.fieldPath == "latticeAnchor",
               case .integer(let coded) = entry.afterValue {
                trajectory.append(UInt64(bitPattern: coded))
            }
        }

        return NodeMotion(
            rowID: rowID,
            volatility: volatility,
            eventCount: eventCount,
            lastEventPhysicalMs: lastMs,
            anchorTrajectory: trajectory)
    }

    /// Classify a node's motion into a write-time anomaly verdict. Pure.
    public static func classify(
        motion: NodeMotion,
        churnThreshold: Double = defaultChurnThreshold
    ) -> NodeAnomaly {
        NodeAnomaly(
            rowID: motion.rowID,
            volatility: motion.volatility,
            isChurning: motion.volatility >= churnThreshold,
            reanchored: motion.reanchored,
            currentAnchor: motion.currentAnchor)
    }
}
