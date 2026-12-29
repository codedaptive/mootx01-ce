// Over 150 lines: recallLocusOnly(...) is one function; splitting its body would be a logic change.
import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - locusOnly lane

    /// Execute a recall through the LocusKit bitmap-index lane.
    ///
    /// Drains `estate.recall(request.frame, now: now)` page by page, drops CorpusKit-tombstoned
    /// drawers from each page, stops once `request.limit` live drawers are held,
    /// and wraps each kept drawer as a `RecallHit` with `score: .locus(1.0)` and
    /// `sources: [.locusBitmap]`. The score of 1.0 signals full confidence
    /// from the bitmap evaluator; ordering is determined by `RecallFrame.ordering`,
    /// not by scoring math, because no multi-lane combiner is active.
    ///
    /// Error propagation: `estate.recall(_:now:)` returns a `RecallStream` and
    /// does not throw; page iteration is non-throwing. Estate-level storage
    /// errors that surface through page iteration would propagate through
    /// Swift concurrency's typed throws. Because `RecallStream` is non-throwing,
    /// no `remap` call is needed here.
    internal func recallLocusOnly(
        estate: LocusKit.Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        handle: EstateHandle,
        now: Date
    ) async throws -> GLKRecallResult {
        // Drain the recall stream produced by the LocusKit bitmap evaluator.
        // The stream's page size is controlled by the estate. Each page is
        // filtered as it arrives, and the drain stops once `request.limit`
        // LIVE drawers are held.
        //
        // CorpusKit tombstones leave before the limit cut (CORPUSKIT_SPEC I-25,
        // ruling R-71). LocusKit visibility still admits a tombstoned drawer, so
        // a tombstoned drawer in the head would take a slot a live drawer should
        // fill. A failed tombstone read empties the lane: no row is served with
        // an unknown tombstone state, `corpus.tombstones` is named below, and the
        // drain ends.
        //
        // B-10a: trace rows are written ONLY for external-origin requests,
        // by the director's central writer in `recall(_:_:now:)` after the lane
        // returns. The inner locus frame therefore never sets traceLimit;
        // internal reads write zero trace rows.
        let stream = await estate.recall(request.frame, now: now)
        let live = liveContentFilter(for: handle)
        var rows: [LocusKit.Drawer] = []
        var tombstoneReadFailed = false
        drain: for await page in stream {
            do {
                let tombstoned = try await live.removed(among: Set(page.rows.map(\.id)))
                rows.append(contentsOf: page.rows.filter { !tombstoned.contains($0.id) })
            } catch {
                GLKLog.kit.warning(
                    "RecallDirector locusOnly: tombstone read for the bitmap drain degraded: \(error, privacy: .public)")
                tombstoneReadFailed = true
                rows = []
                break drain
            }
            // Stop draining once we have enough live candidates for the limit.
            // The stream may have more pages, but we bound retrieval here.
            if rows.count >= request.limit {
                break
            }
        }

        // Apply the hard limit to the live rows.
        let limited = Array(rows.prefix(request.limit))

        // Scoring semantics for the locusOnly lane:
        //   - .raw  — hits returned in RecallFrame.ordering order; this IS raw
        //             behaviour because no multi-lane combiner is active.
        //   - .rrf  — single-lane RRF is rank-preserving over the one locus
        //             cursor, so the ordering equals .raw; this is the real
        //             single-lane behaviour, not a fallback.
        //   - .matrixAware — the locusOnly lane has no matrix scoring pass (the
        //             matrix signals are defined for the unionBest weighted
        //             pipeline). matrixAware therefore FALLS BACK to raw bitmap
        //             ordering, and that fallback is surfaced as the
        //             `locusOnly.matrixAware` degraded stage below so the caller
        //             knows the requested scoring was not the one applied.
        // The hit ordering is identical for all three; only matrixAware records
        // a degraded stage (its request could not be honoured).
        //
        // Seed from the LocusKit recall stream: a failed
        // internal read (liveRows / room-fingerprints / room-drawer / bitmap-
        // eval) names a `locus.*` stage on the stream so a FAILED locus recall
        // is distinguishable from a GENUINE-EMPTY estate. Genuine-empty seeds none.
        // A failed CorpusKit tombstone read at the drain names `corpus.tombstones`.
        var degradedStages: [String] = stream.degradedStages
        if tombstoneReadFailed {
            degradedStages.append("corpus.tombstones")
        }
        if request.scoring == .matrixAware || request.scoring == .discriminative {
            // estateUUID is actor-isolated on LocusKit.Estate, so it is read
            // with `await` here.
            let estateID = await estate.estateUUID.uuidString
            if request.scoring == .matrixAware {
                GLKLog.kit.debug(
                    "RecallDirector locusOnly: matrixAware requested but no matrix pass in this lane — degraded to raw ordering")
                glkEmit(
                    name: GLKMetricName.locusOnlyMatrixAwareFallback,
                    value: 1.0,
                    tags: ["estate_id": estateID],
                    now: now
                )
                degradedStages.append("locusOnly.matrixAware")
            } else {
                // .discriminative: no corpus dense lane in locusOnly path —
                // discrimination factor cannot be computed; degrade to raw.
                GLKLog.kit.debug(
                    "RecallDirector locusOnly: discriminative requested but no corpus in this lane — degraded to raw ordering")
                glkEmit(
                    name: GLKMetricName.locusOnlyDiscriminativeFallback,
                    value: 1.0,
                    tags: ["estate_id": estateID],
                    now: now
                )
                degradedStages.append("locusOnly.discriminative")
            }
        }

        // Per-lane rank capture: the locusOnly lane has exactly one candidate
        // list — rank is the row's position in the limited result.
        var laneRanks: [String: [String: Int]] = [:]
        for (idx, drawer) in limited.enumerated() {
            laneRanks[drawer.id] = ["locus": idx + 1]
        }

        // Wrap each drawer as a RecallHit. The locusOnly lane:
        //   - sources: [.locusBitmap] — the bitmap evaluator produced this hit
        //   - score: .locus(1.0) — full locus-lane confidence; multi-lane
        //     scoring is not active, so this is a sentinel rather than a
        //     computed value
        //   - explanation: ["locusBitmap"] — one token per active lane
        let hits = limited.map { drawer in
            RecallHit(
                id: drawer.id,
                drawer: drawer,
                sources: [.locusBitmap],
                score: .locus(1.0),
                explanation: ["locusBitmap"]
            )
        }

        GLKLog.kit.debug(
            "RecallDirector locusOnly: \(hits.count, privacy: .public) hits returned"
        )

        // locusOnly does not attempt the dense float lane or any corpus/vector
        // stage. Its degradations are: a scoring-fallback (matrixAware requested
        // but unavailable in this lane, set above), any LocusKit recall
        // internal-read failure surfaced via the stream, and a failed CorpusKit
        // tombstone read at the drain. The last two are seeded into
        // degradedStages at the drain above.
        // queryLatticeAnchor is nil for locusOnly — no sketch is compiled for
        // pure bitmap-index recalls, and CognitionKit recipes do not use this lane.
        return GLKRecallResult(
            request: request,
            plan: plan,
            unionProfile: nil,
            hits: hits,
            withheldBySensitivity: stream.withheldBySensitivity,
            degradedStages: degradedStages,
            laneRanks: laneRanks,
            queryLatticeAnchor: nil
        )
    }
}
