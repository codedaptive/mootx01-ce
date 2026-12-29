import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes

/// MindOverlapLens — the conscious "where two minds converge vs
/// diverge" recipe (Lens 9, Federated), privacy-preserving. Each
/// estate's drawers are recalled and fingerprinted locally under a
/// shared hyperplane family (so the spaces are comparable), then reduced
/// to one differentially-private aggregate (NeuronKit `dpSummary`). The
/// overlap comparison uses only the two DP summaries (`summaryOverlap`),
/// never the individual memory content. No individual content crosses the
/// estate boundary.
///
/// The recipe entry point is `MindOverlapLens`. The result type
/// `MindOverlap` is the bare value type; the recipe namespace is suffixed
/// to avoid shadowing it, per the lens naming convention. `EstateDivergenceLens`
/// is a separate recipe that reads both estates' room distributions directly.
///
/// The shared family and DP seed are derived deterministically from both
/// estate UUIDs. That is the role the pairing handshake plays: a shared
/// nonce so both sides reduce into comparable, comparably-noised spaces.
/// The federation transport (PairingHandshake exchange across a real
/// boundary) lives above this recipe. This file holds the
/// privacy-preserving computation. Read-only (B-6, I-6).
public enum MindOverlapLens {

    /// Differential-privacy budget for the aggregate. Epsilon is high enough
    /// that the aggregate stays informative on modest estates. Delta follows
    /// the DP reduction's contract.
    private static let epsilon = 8.0
    private static let delta = 1e-6
    /// k-anonymity above 1 keeps only bits SHARED by several memories. The
    /// summary becomes the estate's dominant structure instead of a
    /// near-all-ones saturation. (At k = 1, any bit a single drawer sets
    /// survives, and every estate looks identical.)
    private static let kAnonymity = 3

    /// The shared key of two estates: both `uuidString`s (uppercase), the
    /// lesser first, joined by `|`. It seeds both the fingerprint families and
    /// the DP noise (p2 ruling R-FP-CASE A).
    static func sharedKey(_ a: UUID, _ b: UUID) -> String {
        let (a, b) = (a.uuidString, b.uuidString)
        return a <= b ? "\(a)|\(b)" : "\(b)|\(a)"
    }

    /// Compute the privacy-preserving overlap between estate `handleA`
    /// and estate `handleB`, recalling each with `frame`. Reads each
    /// estate independently, reduces each to a DP summary under a shared
    /// family + seed, and compares only the summaries. Either estate
    /// empty ⇒ overlap 0. Read-only; a recall failure propagates.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handleA: EstateHandle,
        handleB: EstateHandle,
        frame: LocusKit.RecallFrame,
        now: Date
    ) async throws -> MindOverlap {
        try await run(reads: kit, handleA: handleA, handleB: handleB, frame: frame, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handleA: EstateHandle,
        handleB: EstateHandle,
        frame: LocusKit.RecallFrame,
        now: Date
    ) async throws -> MindOverlap {
        // Shared family key and DP seed from both estate UUIDs (symmetric), so
        // both sides fingerprint into the same space and add comparable noise.
        let sharedKey = Self.sharedKey(handleA.estateUUID, handleB.estateUUID)
        let seed = FNV.hash64(sharedKey)
        let families = EstateFingerprintFamilies(estateUUID: sharedKey)

        func summarize(_ handle: EstateHandle) async throws -> (Fingerprint256, Int) {
            let drawers = try await reads.recall(handle, frame, now: now)
            let fingerprints = drawers.map { families.fingerprint(of: $0) }
            let summary = NeuronKit.dpSummary(
                fingerprints: fingerprints, epsilon: epsilon, delta: delta,
                kAnonymity: kAnonymity, seed: seed)
            return (summary, drawers.count)
        }

        let (summaryA, aCount) = try await summarize(handleA)
        let (summaryB, bCount) = try await summarize(handleB)

        // Sufficiency is computed from the raw recalled counts, but only the
        // yes/no result is returned. Exact per-estate counts stay in the recipe,
        // because returning them would undo the DP noise on the summary.
        let aSufficient = aCount >= kAnonymity
        let bSufficient = bCount >= kAnonymity

        // Below k-anonymity, no fingerprint bit can reach the DP-OR threshold.
        // Both summaries would collapse to noise-only aggregates, and
        // summaryOverlap would return a false 1.0 for unrelated tiny estates.
        // Fewer than k recalled drawers is insufficient data, so overlap is 0.
        // This also covers the empty estate, since 0 < kAnonymity.
        guard aSufficient, bSufficient else {
            return MindOverlap(overlap: 0, aSufficient: aSufficient, bSufficient: bSufficient)
        }

        return MindOverlap(
            overlap: NeuronKit.summaryOverlap(summaryA, summaryB),
            aSufficient: aSufficient, bSufficient: bSufficient)
    }
}
