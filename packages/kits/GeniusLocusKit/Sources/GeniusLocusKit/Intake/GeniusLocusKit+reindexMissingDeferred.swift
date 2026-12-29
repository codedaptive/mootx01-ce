import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// Deferred variant of `reindexMissing` for bulk-import tails: counts
    /// the missing set synchronously (the caller's report number), then
    /// runs the backfill — auto-continued passes, Merkle rollup, C3 marker —
    /// with no retrain tail on a DETACHED task and returns. The task then
    /// requests a basis retrain from the resident's duty worker when a
    /// resident transport is present. This is
    /// the `moot_palace_import`/`moot_reindex` background contract applied
    /// at the kit seam: an import returns when its rows are durable;
    /// encode convergence is watched via `moot_drain_status` /
    /// `moot_rebuild_status`.
    ///
    /// The derived-rebuild span is opened BEFORE this returns and closed by
    /// the detached task, so `moot_rebuild_status` never reads idle in the
    /// scheduling gap between return and the backfill's first pass (spans
    /// are a count, so this one nests over `reindexMissing`'s own).
    ///
    /// Every exit ends with the fact pass: the backfill through
    /// `reindexMissing`, and the two early exits (no Corpus, nothing missing)
    /// through `payOwedFactVectorsDetached`, so the facts a seed filed are
    /// given their span vectors whether or not a drawer needed encoding.
    ///
    /// - Parameters:
    ///   - among: The drawer IDs this call is responsible for (an import
    ///     passes the IDs of its own seed records); nil covers the whole
    ///     estate. Drawers outside the set are neither counted nor queued.
    /// - Returns: The number of drawers that still need encoding — for a
    ///   fresh import, exactly the non-empty records just written, minus any
    ///   that are already indexed or already have a live job.
    func reindexMissingDeferred(
        handle: EstateHandle,
        now: Date,
        among: Set<String>? = nil
    ) async throws -> Int {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        guard let corpus = corpusKits[handle] else {
            payOwedFactVectorsDetached(handle, now: now)
            return 0
        }
        let estate = try estate(for: handle)

        // Exact pending count: the same bounded sweep the backfill runs
        // (`missingDrawerChanges`), counting only.
        let pending = try await missingDrawerChanges(corpus: corpus, estate: estate, among: among, now: now).changes.count
        if pending == 0 {
            GLKLog.kit.info(
                "reindexMissingDeferred: nothing to index for estate \(handle.estateUUID, privacy: .public) — no backfill scheduled")
            payOwedFactVectorsDetached(handle, now: now)
            return 0
        }

        let span = openDerivedRebuildSpan(handle)
        Task.detached { [self] in
            do {
                // An import tail encodes and returns; the basis retrain is
                // requested, not run here: queued for the resident's duty
                // worker, or left to `mootx01 drain` / `moot_reindex` on a
                // stdio serve, which does only what it is asked.
                let n = try await reindexMissing(handle: handle, now: now, retrainTail: false, among: among)
                GLKLog.kit.info(
                    "reindexMissingDeferred: background backfill complete — \(n, privacy: .public) drawers to full coverage for estate \(handle.estateUUID, privacy: .public)")
            } catch {
                GLKLog.kit.error(
                    "reindexMissingDeferred: background backfill failed for estate \(handle.estateUUID, privacy: .public): \(error, privacy: .public)")
            }
            // The span token belongs to this open of the estate: when the
            // estate was closed (and perhaps reopened) while the backfill ran,
            // this close is ignored and the new open's spans keep their count.
            await closeDerivedRebuildSpan(handle, span)
            await requestRetrainIfResident(handle, now: now)
        }
        return pending
    }
}
