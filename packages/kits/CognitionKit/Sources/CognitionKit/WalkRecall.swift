// WalkRecall.swift
//
// An escalation-ladder recall recipe that runs cheap stages first and stops
// at the first stage that yields a confident result.
//
// Stage order (cascade study § 5):
//   Stage 1: ShapedRecall with the "session_hybrid" preset, pool 20.
//             Cheap and recency-aware; covers the "I just filed this" query.
//   Stage 2: PreciseRecall with "hamming+text" composition.
//             Covers factual (hamming-dominant) and paraphrase-leaning
//             (text-dominant) queries.
//
// Stop criterion: topGap ≥ 0.25, the HIGH_MARGIN threshold from
// RecallDiscrimination. It is replicated as `stopThreshold` so CognitionKit
// does not import AriaMcpKit.
//
// Federation: TierAscendingQuery.computeLocal supplies the tier-ascending
// protocol for the local scope, and only that path runs. Federation tiers are
// not exercised; only the local estate is read (COGNITIONKIT_SPEC § 4.11).
//
// Boundary discipline (spec B-1/B-2): this recipe holds no substrate state
// and owns no math. Its only substrate touches are at most two sequential
// GLK recall verbs (one per stage). It SEQUENCES: run Stage 1, evaluate
// the stop criterion, optionally run Stage 2.
//
// Determinism: both GLK recall calls are deterministic given the same estate.
// The evaluation path never calls Date().

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

// MARK: - WalkRecall namespace

/// WalkRecall — escalation-ladder recall recipe.
///
/// Runs cheap-first stages and stops at the first stage that meets the
/// confidence threshold. It is a static enum namespace and does not conform
/// to `Recipe`, because its primary contract is `WalkRecallOutcome`.
///
/// Stage 1 is cheap (session_hybrid preset, pool 20). Stage 2 escalates to
/// precise re-ranking only when Stage 1's top-gap is below the stop threshold.
public enum WalkRecall {

    // MARK: - Stage configuration constants

    /// Stage 1 preset. "session_hybrid" is recency-aware and cheap, and it
    /// handles the "I just filed this" query class (cascade study § 5).
    public static let stage1Preset = "session_hybrid"

    /// Stage 1 candidate pool (cascade study § 5). Stage 2 uses
    /// `PreciseRecall.defaultPool`, not this value.
    public static let stage1Pool = 20

    /// Stage 2 composition (cascade study § 5). "hamming+text" covers factual
    /// (hamming-dominant) and paraphrase-leaning (text-dominant) queries
    /// without choosing between the two signal families.
    public static let stage2Composition = "hamming+text"

    /// topGap a Stage 1 result must reach to count as confident. Equal to
    /// RecallDiscrimination.HIGH_MARGIN in AriaMcpKit; change both together.
    /// Replicated here so CognitionKit does not import AriaMcpKit.
    public static let stopThreshold: Double = 0.25

    /// Division-by-zero guard for topGap. Matches RecallDiscrimination.EPS.
    private static let eps: Double = 1e-9

    // MARK: - Public entry point

    /// Run the walk-recall escalation ladder.
    ///
    /// Stage 1 (ShapedRecall / session_hybrid, pool 20) runs first. If its
    /// top-gap ≥ 0.25, the result is returned immediately (stoppedEarly: true).
    /// Otherwise Stage 2 (PreciseRecall / hamming+text) runs and its result is
    /// returned (stoppedEarly: false). Peer, fleet, and industry federation is
    /// not implemented.
    ///
    /// - Parameters:
    ///   - kit:    the GeniusLocusKit actor.
    ///   - handle: the estate to recall against.
    ///   - query:  the search query text (drives BM25 + vector).
    ///   - filter: the recall filter chain entry (e.g. `.unconfirmed`).
    ///   - limit:  how many ranked matches to return.
    ///   - now:    caller-supplied timestamp, forwarded to Stage 1's
    ///             ShapedRecall/hybridRecall telemetry and to Stage 2's
    ///             PreciseRecall, whose GLK recall runs at it. The recipe never
    ///             reads the clock.
    /// - Returns: `WalkRecallOutcome` with the results and which stage ran.
    /// - Throws: any upstream GLK recall error, unchanged.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        now: Date
    ) async throws -> WalkRecallOutcome {
        try await run(reads: kit, kit: kit, handle: handle, query: query,
                      filter: filter, limit: limit, now: now)
    }

    // MARK: - Stop criterion helper

    /// True when the score list meets the stop criterion (topGap ≥ stopThreshold).
    ///
    /// Formula as in RecallDiscrimination.classify's HIGH_MARGIN arm:
    ///   topGap = (s0 - s1) / max(|s0|, eps)  ≥  stopThreshold (0.25)
    ///
    /// Edge cases:
    ///   - Empty list  → NOT confident (escalate): Stage 1 finding nothing is a
    ///     signal to try harder, not to stop.
    ///   - Single item → confident (stop): nothing to disambiguate; Stage 2
    ///     cannot improve on a single-result list.
    internal static func isConfident(_ scores: [Double]) -> Bool {
        guard !scores.isEmpty else {
            return false
        }
        guard scores.count >= 2 else {
            return true
        }
        let s0 = scores[0]
        let s1 = scores[1]
        let denom = max(abs(s0), eps)
        let topGap = (s0 - s1) / denom
        return topGap >= stopThreshold
    }
}
