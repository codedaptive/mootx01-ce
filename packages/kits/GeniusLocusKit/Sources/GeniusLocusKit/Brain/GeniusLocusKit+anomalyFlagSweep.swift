// GeniusLocusKit+anomalyFlagSweep.swift
//
// Container-cohesion anomaly-flag sweep for GeniusLocusKit (§11.18,
// anomalous-flag recall prefilter; ADR-026, spec § CHESTS).
//
// Scores each drawer's mean shingle-similarity to its peers in the same
// CONTAINER (a chest, or the room itself while the room has never been
// re-binned), derives z-scores from the container's cohesion distribution,
// and sets/clears bit 26 (`isAnomalous`) of `operationalBitmap`.
//
// Design mirrors the cohesion math in CognitionKit's Contradiction
// recipe (ShingleSimilarity.similarity + negative-z outlier gate),
// but writes a PERSISTENT flag instead of returning a transient list.
// The sweep lives in GeniusLocusKit (not NeuronKit) because it calls
// the write primitive `Estate.setAnomalousFlag` — a LocusKit write
// that GeniusLocusKit owns as the composition layer. NeuronKit depends
// on GeniusLocusKit, so the reverse direction (GLK importing NeuronKit)
// would create a circular dependency.
//
// SubstrateML is the direct dependency for AnomalyDetection,
// ShingleSimilarity and CohesionRoster.
//
// Sweep properties:
//   • Container minimum size: 3 drawers (z-score not meaningful for < 3 peers)
//   • Cohesion metric: mean char-3-shingle Jaccard to all container peers
//   • Gate: z-score ≤ −threshold (low-cohesion outlier) → isAnomalous = true
//   • Default threshold: 2.0 (≈ 2σ below-mean cutoff)
//   • Derived signal: no audit event, no lifecycle/lineage field touched
//   • Incremental: a roster row per container (queue checkpoint store,
//     stream `anomaly-sweep-checkpoints`) keeps every member's exact
//     integer sum of quantised similarities to its peers (CohesionRoster).
//     A write that adds or removes a drawer costs one pass over the
//     container, not a square; the square is paid once, on a container's
//     first scoring, and a container is at most `ChestPlacement.capacity`
//     drawers, so it is bounded. A container at or above capacity is not
//     scored: its room is owed a re-bin (ChestRebin.swift) instead.
//   • Retained owed set: the containers owed a scoring are listed from the
//     tree once per open and kept in the kit (`anomalySweepOwedByHandle`);
//     the audit fold and the dirty marks add to the set, a scored container
//     leaves it. Listing every container of every room per batch cost hours
//     on a 25,000-container estate (measured).
//   • Fallback: a member whose old content cannot be recovered (expunged,
//     or a digest that no longer matches) rescores the container whole and
//     replaces the roster.
//   • `anomalyFlagSweep` remains the whole-estate form (tests, operator
//     tooling): every container rescored whole.

import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import LocusKit
import SubstrateML

// MARK: - Anomaly flag sweep

extension GeniusLocusKit {

    // MARK: Whole-estate form

    /// Score every container whole and set/clear bit 26 (`isAnomalous`) on
    /// every drawer, replacing every roster.
    ///
    /// This is a DERIVED SIGNAL write: no audit event, no supersession cascade,
    /// no lifecycle or lineage field touched. The bit is owned entirely by this
    /// sweep and should not be set through any other path.
    ///
    /// The resident does not call this: on a large estate it is minutes of
    /// pure compute. The resident pays `runAnomalySweepBatch` through the duty
    /// queue, which scores only containers touched since their last scoring,
    /// incrementally.
    ///
    /// - Parameters:
    ///   - handle: The estate handle to sweep. Must be open in this kit.
    ///   - threshold: Z-score threshold; drawers with z ≤ −threshold are
    ///     flagged. Default `anomalySweepDefaultThreshold` (2.0).
    ///   - now: Caller-supplied instant (deterministic clock discipline).
    /// - Returns: Count of drawers whose bit 26 changed state.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    public func anomalyFlagSweep(
        handle: EstateHandle,
        threshold: Float32 = GeniusLocusKit.anomalySweepDefaultThreshold,
        now: Date
    ) async throws -> Int {
        let estate = try estate(for: handle)
        let checkpoints = try await factCheckpoints(handle)
        var changed = 0
        for entry in try await estate.roomLevelFingerprints() {
            for range in try await estate.containers(in: entry.wing, room: entry.room) {
                let container = AnomalyContainer(nodeId: range.chestNodeId, wing: entry.wing, room: entry.room)
                changed += try await scoreContainer(estate: estate, checkpoints: checkpoints, container: container,
                                                    threshold: threshold, whole: true, now: now)
            }
        }
        GLKLog.kit.debug(
            "anomalyFlagSweep: \(changed, privacy: .public) drawer(s) updated")
        return changed
    }
}
