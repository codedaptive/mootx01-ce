import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Contradiction / odd-one-out — the conscious "what doesn't fit"
/// recipe (Lens 5, Surprise). Recall a set, score each drawer's content
/// cohesion with its peers (mean shingle similarity), and flag the ones
/// whose cohesion is anomalously LOW (a negative-z outlier): the memory in
/// tension with the rest. The estate notices when something doesn't belong.
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing. Recall via GLK,
/// NeuronKit `shingleSimilarity` for cohesion, and NeuronKit `anomalies`
/// (which surfaces SubstrateML's AnomalyDetection). Read-only (B-6, I-6).
public enum Contradiction {

    /// Flag drawers that don't fit the recalled set: cohesion[i] = mean
    /// content shingle-similarity of drawer i to the others; a drawer
    /// whose cohesion is a negative-z outlier (below the set, beyond
    /// `threshold`) is in tension. Needs at least 3 drawers to define
    /// "fit". Read-only; a recall failure propagates.
    ///
    /// Per LOCUSKIT_SPEC § 5 B-12, `.structured` hydration returns `content = ""`
    /// unless the filter chain has a content predicate or hydration is
    /// `.full`. This recipe needs the body for shingle similarity, so the
    /// hydration level is overridden to `.full` unconditionally. The rest
    /// of the frame (filter chain, limit, ordering, asOf) is preserved as
    /// supplied.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        threshold: Float,
        now: Date
    ) async throws -> ContradictionOutput {
        try await run(reads: kit, handle: handle, frame: frame, threshold: threshold, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        threshold: Float,
        now: Date
    ) async throws -> ContradictionOutput {
        var fullFrame = frame
        fullFrame.hydrationLevel = .full
        let drawers = try await reads.recall(handle, fullFrame, now: now)
        let count = drawers.count
        guard count >= 3 else {
            return ContradictionOutput(outliers: [], considered: count)
        }

        // Per-drawer cohesion: mean shingle-similarity to every other
        // drawer.
        let cohesion = drawers.indices.map { i -> Float in
            var sum: Float = 0
            for j in drawers.indices where i != j {
                sum += NeuronKit.shingleSimilarity(drawers[i].content, drawers[j].content)
            }
            return sum / Float(count - 1)
        }

        // Low-cohesion outliers (negative z) are the contradictions.
        let outliers = NeuronKit.anomalies(values: cohesion, threshold: threshold)
            .filter { $0.zScore < 0 }
            .map { drawers[$0.index].id }

        return ContradictionOutput(outliers: outliers, considered: count)
    }
}
