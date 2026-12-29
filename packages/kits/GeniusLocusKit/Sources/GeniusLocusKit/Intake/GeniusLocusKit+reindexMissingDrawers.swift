import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The drawer pass of `reindexMissing`: runs the shared sweep, enqueue
    /// passes and Merkle rollup (`enqueueMissingInPasses`), awaiting each
    /// pass's encode jobs on the gated worker (`awaitReindexPass`), then the
    /// drain or retrain tail and the reindex-complete marker.
    ///
    /// The handle resolves through the registry first (SPEC B-2): a closed,
    /// never-opened or mid-close handle throws `estateNotOpen`, even while a
    /// Corpus is still registered for it. An open estate with no Corpus
    /// returns 0, and so does one with nothing missing (no tail, no marker).
    internal func reindexMissingDrawers(
        handle: EstateHandle,
        now: Date,
        retrainTail: Bool,
        among: Set<String>?,
        drainWaitBudget: Duration?
    ) async throws -> Int {
        let estate = try estate(for: handle)
        // An open estate with no Corpus has no semantic lane to feed.
        guard let corpus = corpusKits[handle] else { return 0 }
        // moot_rebuild_status span: open for the whole backfill (incl. the
        // retrain tail), closed on every exit path.
        let span = openDerivedRebuildSpan(handle)
        defer { closeDerivedRebuildSpan(handle, span) }

        guard let passes = try await enqueueMissingInPasses(
            handle: handle, among: among, now: now,
            afterPass: { try await self.awaitReindexPass($0, handle: handle) }),
            passes.missing > 0
        else { return 0 }
        let total = passes.enqueued

        // The sweep saw the WHOLE missing set: classify the import size on it.
        // Small = the missing set is under deltaReindexThresholdPercent of
        // the sources already indexed. An EMPTY corpus is never small (a
        // cold initial load must take the full train-once+embed-once path).
        // The drain worker embeds every job through the live basis either
        // way; this decision picks the tail: a small delta awaits the encode
        // drain barrier and keeps the live-basis embeds, a large one runs (or
        // leaves to the caller) the full-corpus retrain (`corpus.reindex`),
        // which retrains the basis and re-embeds every Drawer into a shadow
        // generation.
        let smallDelta = passes.indexedCount > 0
            && passes.missing * 100
                < passes.indexedCount * Self.deltaReindexThresholdPercent

        if smallDelta {
            let drainWaitStart = ContinuousClock.now
            try await awaitDrainRetryingTimeout(
                window: reindexDrainWindow,
                budget: drainWaitBudget,
                elapsed: { drainWaitStart.duration(to: .now) },
                attempt: { timeout in try await corpus.awaitIngestDrain(timeout: timeout) },
                onTimeout: { error in
                    GLKLog.kit.warning(
                        "reindexMissing: drain wait timed out (\(String(describing: error), privacy: .public)) for estate \(handle.estateUUID, privacy: .public); waiting again")
                })
            GLKLog.kit.info(
                "reindexMissing: small delta (\(total, privacy: .public) drawers) embedded via the live basis for estate \(handle.estateUUID, privacy: .public) — full retrain skipped (moot_reindex retrains on demand)")
        } else if !retrainTail {
            // An import tail: the basis is left to whoever asks (the
            // resident's queued retrain-basis duty, `mootx01 drain`, or
            // `moot_reindex`).
            GLKLog.kit.info(
                "reindexMissing: large delta (\(total, privacy: .public) drawers) encoded for estate \(handle.estateUUID, privacy: .public) — basis retrain left to the caller")
        } else {
            // Full-corpus embedding-basis retrain, so the DENSE (semantic /
            // vector / RAG) recall lane is query-ready the moment the import
            // cycle completes.
            //
            // The passes above enqueue the missing Drawers (up to 1000 passes),
            // and their jobs BM25 (lexical) index each Drawer as they drain —
            // but bulk ingest
            // deliberately does NOT embed. A query term that appears only in an
            // unembedded Drawer reads dense_lane:dark:vocabMiss until the basis
            // is trained on the whole corpus and every Drawer embedded into that
            // space. CorpusKit reindex does exactly that (train over all active
            // Drawers, then re-embed → one index rebuild). Lexical (BM25)
            // and structured (Locus) recall are already live for each Drawer
            // once its job drains; THIS is the step that lights up semantic
            // recall, so it belongs at the tail of the import cycle, not on a
            // later cadence.
            try await corpus.reindex(now: now)
        }

        // C3 reindex-completion marker: the CYCLE tier-3 boundary — a row's
        // own novel vocabulary is semantically findable only after the first
        // basis retrain that follows it, and this is the one chokepoint every
        // reindex driver (moot_reindex tool, import tail, settle) flows
        // through. Estate-anchored like the dream brackets; same flag, same
        // best-effort-but-logged posture as the A2 markers. Sealed even on
        // the small-delta path (the live-basis embed still completes encode
        // coverage; the marker's rows count says what this pass indexed).
        if Self.encodeMarkersEnabled {
            do {
                try await estate.appendReindexCompleteMarker(
                    rowCount: total,
                    unitSessionID: UUID().uuidString.lowercased(),
                    at: now
                )
            } catch {
                GLKLog.kit.warning("reindexComplete marker failed: \(error, privacy: .public)")
            }
        }

        return total
    }
}
