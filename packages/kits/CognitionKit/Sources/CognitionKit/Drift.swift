import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Drift: the conscious "what's changed about you" recipe (Lens 5,
/// Surprise). Recalls a set, splits it by event time into a before-window
/// and an after-window, builds each window's distribution over rooms, and
/// measures how far the after-window has drifted (Jensen-Shannon / KL via
/// NeuronKit `drift`). "Your filing shifted across April."
///
/// The split uses `eventTime` (the memory's original event clock), not
/// `filedAt` (the ingest clock). For live-capture drawers the two coincide.
/// For back-dated bulk ingest they differ, and splitting on `filedAt` would
/// put the whole back-dated corpus in the after-window. `eventTime` is always
/// non-nil on a Drawer. It resolves to `filedAt` at capture when the caller
/// gives no explicit event time.
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing. Recall via GLK,
/// then NeuronKit drift, which surfaces SubstrateML's InformationTheory.
/// Read-only (B-6, I-6).
public enum Drift {

    /// Measure parentNodeId-distribution drift between drawers whose
    /// event time is before `splitAt` and those at/after it. A window
    /// with no drawers yields zero drift (nothing to compare).
    /// Read-only; a recall failure propagates.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        splitAt: Date,
        now: Date
    ) async throws -> DriftOutput {
        try await run(reads: kit, handle: handle, frame: frame, splitAt: splitAt, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        splitAt: Date,
        now: Date
    ) async throws -> DriftOutput {
        let drawers = try await reads.recall(handle, frame, now: now)

        var before: [String: Double] = [:]
        var after: [String: Double] = [:]
        for drawer in drawers {
            // Split on eventTime, not filedAt. For back-dated corpora the two differ,
            // and eventTime gives the "when did this happen" partition.
            if drawer.eventTime < splitAt {
                before[drawer.parentNodeId, default: 0] += 1
            } else {
                after[drawer.parentNodeId, default: 0] += 1
            }
        }
        let beforeCount = Int(before.values.reduce(0, +))
        let afterCount = Int(after.values.reduce(0, +))

        guard beforeCount > 0, afterCount > 0 else {
            return DriftOutput(
                drift: DriftScore(jensenShannon: 0, klDivergence: 0),
                beforeCount: beforeCount, afterCount: afterCount)
        }

        // Shared support across both windows. Sorted, so bin order is deterministic.
        let vocabulary = Set(before.keys).union(after.keys).sorted()

        // Laplace add-0.5 smoothing over the shared vocabulary.
        //
        // Without smoothing, a bin present in one window only gives p = 0 or q = 0
        // for that term. NeuronKit's klDivergence skips q = 0 terms, but a bin with
        // p > 0 and q = 0 still adds a finite term, and the shared negative terms can
        // push KL below zero. Smoothing with ε = 0.5 per bin gives every bin support
        // in both distributions, so KL ≥ 0 holds.
        //
        // ε = 0.5 is the Jeffreys / Krichevsky–Trofimov prior: small enough not to
        // swamp small counts.
        let epsilon = 0.5
        let n = Double(vocabulary.count)
        let smoothedBeforeTotal = Double(beforeCount) + n * epsilon
        let smoothedAfterTotal = Double(afterCount) + n * epsilon

        let p = vocabulary.map {
            Float(((before[$0] ?? 0) + epsilon) / smoothedBeforeTotal)
        }
        let q = vocabulary.map {
            Float(((after[$0] ?? 0) + epsilon) / smoothedAfterTotal)
        }

        // Renormalize in Float32 so ∑p = ∑q = 1 as NeuronKit's InformationTheory sees
        // them. Float32 accumulation over N terms drifts from 1 when N > 1, and
        // dividing by the Float32 sum corrects it.
        let pSum = p.reduce(0, +)
        let qSum = q.reduce(0, +)
        let pNorm = p.map { $0 / pSum }
        let qNorm = q.map { $0 / qSum }

        return DriftOutput(
            drift: NeuronKit.drift(from: pNorm, to: qNorm),
            beforeCount: beforeCount, afterCount: afterCount)
    }
}
