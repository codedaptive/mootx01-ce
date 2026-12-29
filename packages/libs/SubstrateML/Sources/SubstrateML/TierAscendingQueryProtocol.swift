// TierAscendingQueryProtocol.swift
//
// Part of the tier-ascending query protocol; the overview is in TierAscendingQuery.swift.

import Foundation
import SubstrateTypes

public enum TierAscendingQueryProtocol {

    /// Step 1: compute the exact local result. Wrapper over a
    /// CognitionKit primitive dispatch.
    public static func computeLocal(query: TierAscendingQuery,
                                    dispatch: (String, Data) -> RecallResult) -> RecallResult {
        return dispatch(query.primitiveName, query.primitiveInput)
    }

    /// Step 4 (peer side): apply DP to the local result before
    /// returning. The peer's contribution is scored, then Laplace
    /// noise of scale 1/epsilon is added to each row's score.
    public static func applyDPToContribution(_ result: RecallResult,
                                             budget: DPParameters,
                                             rngSeed: UInt64) -> RecallResult {
        var rng = SplitMix64(seed: rngSeed)
        let scale = 1.0 / budget.epsilon
        let noised = result.rows.map { score -> RecallScore in
            let noise = Float32(DPORReduction.laplaceNoise(scale: scale, rng: &rng))
            return RecallScore(rowId: score.rowId, score: score.score + noise)
        }
        let ci: (Float32, Float32) = (-1.96 * Float32(scale), 1.96 * Float32(scale))
        // Suppress exact per-component distances at the DP boundary so they do not leak
        // alongside noisy scores. The originator's combine uses its own local breakdown.
        return RecallResult(rows: noised,
                            breakdown: DistanceBreakdown(),
                            confidenceInterval: ci,
                            primitiveName: result.primitiveName)
    }

    /// Step 5: combine local exact result with noisy peer responses.
    /// Combine rule: union by RowId, sum scores, sort descending.
    /// The combined result carries the local breakdown and the widest
    /// confidence interval from any peer.
    public static func combine(local: RecallResult,
                               peers: [PeerResponse]) -> RecallResult {
        var combined: [RowId: Float32] = [:]
        for s in local.rows {
            combined[s.rowId, default: 0] += s.score
        }
        var widestCI: (Float32, Float32)? = nil
        for peer in peers {
            for s in peer.contribution.rows {
                combined[s.rowId, default: 0] += s.score
            }
            if let ci = peer.contribution.confidenceInterval {
                if widestCI == nil
                    || (ci.upper - ci.lower) > (widestCI!.1 - widestCI!.0) {
                    widestCI = ci
                }
            }
        }
        let merged = combined
            .map { RecallScore(rowId: $0.key, score: $0.value) }
            .sorted { lhs, rhs in
                if lhs.score != rhs.score { return lhs.score > rhs.score }
                return lhs.rowId < rhs.rowId
            }
        return RecallResult(rows: merged,
                            breakdown: local.breakdown,
                            confidenceInterval: widestCI,
                            primitiveName: local.primitiveName)
    }
}
