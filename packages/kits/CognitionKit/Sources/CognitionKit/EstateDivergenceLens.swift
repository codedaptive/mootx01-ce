import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// EstateDivergenceLens: compares two estates' room distributions by
/// Jensen-Shannon / KL divergence (NeuronKit `drift`). Low means organized
/// alike, high means they diverge. The coordinator holds both estates, so
/// this is one recipe over two handles.
///
/// The entry point is `EstateDivergenceLens`. The suffix avoids shadowing
/// the `EstateDivergence` result type.
///
/// Not MindOverlap (Lens 9). MindOverlap is privacy-preserving federation: it
/// computes divergence from DP summaries, and neither side reads the other's
/// content. This recipe reads both estates' distributions directly, so it is
/// not private. It is named for what it does.
///
/// Layer discipline (SPEC § 7 B-1/B-2): recall each estate via GLK, then
/// NeuronKit drift. Read-only (B-6, I-6). One `RecallFrame` serves both recalls.
public enum EstateDivergenceLens {

    /// Room-name → drawer count over a recalled set. Resolves each
    /// drawer's `parentNodeId` to its room display name via the estate's
    /// node tree, so the vocabulary is human-readable and consistent
    /// across estates that share room names.
    private static func roomCounts(
        _ drawers: [Drawer],
        nodeNames: [String: (wing: String, room: String)]
    ) -> [String: Double] {
        drawers.reduce(into: [:]) { counts, drawer in
            let room = nodeNames[drawer.parentNodeId]?.room ?? drawer.parentNodeId
            counts[room, default: 0] += 1
        }
    }

    /// Divergence between estate `handleA` and estate `handleB` over
    /// their room distributions, recalling each with `frame`. Either
    /// estate empty ⇒ zero divergence (nothing to compare). Read-only;
    /// a recall failure propagates.
    ///
    /// Distributions are keyed by resolved room names (not parentNodeId
    /// UUIDs), so estates with identically-named rooms compare correctly.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handleA: EstateHandle,
        handleB: EstateHandle,
        frame: LocusKit.RecallFrame,
        now: Date
    ) async throws -> EstateDivergence {
        try await run(reads: kit, handleA: handleA, handleB: handleB, frame: frame, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handleA: EstateHandle,
        handleB: EstateHandle,
        frame: LocusKit.RecallFrame,
        now: Date
    ) async throws -> EstateDivergence {
        let drawersA = try await reads.recall(handleA, frame, now: now)
        let drawersB = try await reads.recall(handleB, frame, now: now)

        guard !drawersA.isEmpty, !drawersB.isEmpty else {
            return EstateDivergence(
                divergence: DriftScore(jensenShannon: 0, klDivergence: 0),
                aCount: drawersA.count, bCount: drawersB.count)
        }

        let nodeIdsA = Array(Set(drawersA.map(\.parentNodeId)))
        let nodeIdsB = Array(Set(drawersB.map(\.parentNodeId)))
        let namesA = try await reads.resolveNodeNames(handleA, parentNodeIds: nodeIdsA)
        let namesB = try await reads.resolveNodeNames(handleB, parentNodeIds: nodeIdsB)

        let roomsA = roomCounts(drawersA, nodeNames: namesA)
        let roomsB = roomCounts(drawersB, nodeNames: namesB)
        let vocabulary = Set(roomsA.keys).union(roomsB.keys).sorted()
        let p = vocabulary.map { Float((roomsA[$0] ?? 0) / Double(drawersA.count)) }
        let q = vocabulary.map { Float((roomsB[$0] ?? 0) / Double(drawersB.count)) }

        return EstateDivergence(
            divergence: NeuronKit.drift(from: p, to: q),
            aCount: drawersA.count, bCount: drawersB.count)
    }
}
