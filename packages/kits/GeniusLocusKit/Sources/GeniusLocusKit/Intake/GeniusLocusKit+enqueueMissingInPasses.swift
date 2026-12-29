import CorpusKit
import Foundation
import LocusKit

extension GeniusLocusKit {
    /// The sweep, enqueue passes and Merkle rollup shared by
    /// `enqueueMissingDrawers` and `reindexMissingDrawers`.
    ///
    /// Sweeps the drawers among `among` (every drawer when nil) for ones the
    /// Corpus has not indexed, queues their encode jobs in passes of at most
    /// `reindexMaxJobs`, calls `afterPass` after each pass's enqueue, then rolls
    /// up the Merkle roots of the rooms and wings those drawers live in (the
    /// whole tree when `among` is nil). Nothing missing: no pass and no rollup.
    ///
    /// - Parameters:
    ///   - handle: The estate to sweep.
    ///   - among: The drawer IDs the caller is responsible for; nil sweeps
    ///     every active drawer.
    ///   - now: The write instant of every queued job and the rollup.
    ///   - afterPass: Run after each pass's jobs are queued, with the Corpus.
    /// - Returns: nil when the estate has no Corpus; otherwise the number of
    ///   jobs queued (drawers a live encode job covers at pass time, and
    ///   drawers indexed since the sweep, are skipped), the size of the missing
    ///   set the sweep found, and the number of sources the Corpus had indexed
    ///   at sweep time.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the handle is not in
    ///   the registry, or when the estate is closed or reopened between passes
    ///   or before the rollup; any sweep, enqueue, `afterPass` or rollup error.
    func enqueueMissingInPasses(
        handle: EstateHandle,
        among: Set<String>?,
        now: Date,
        afterPass: (CorpusContentEngine) async throws -> Void
    ) async throws -> (enqueued: Int, missing: Int, indexedCount: Int)? {
        let estate = try estate(for: handle)
        guard let corpus = corpusKits[handle] else { return nil }

        let sweep = try await missingDrawerChanges(corpus: corpus, estate: estate, among: among, now: now)
        let missing = sweep.changes

        if missing.isEmpty {
            GLKLog.kit.info(
                "reindexMissing: nothing to index for estate \(handle.estateUUID, privacy: .public) — reindex tail skipped")
            return (0, 0, sweep.indexedCount)
        }

        var enqueued = 0
        var cursor = 0
        for _ in 0..<1000 {
            guard cursor < missing.count else { break }
            if let hook = reindexPassStartHookForTests {
                reindexPassStartHookForTests = nil
                try await hook()
            }
            try requireStillOpen(handle, corpus: corpus)
            let live = try await corpus.liveEncodeContentIDs()
            let batch = missing[cursor..<min(cursor + reindexMaxJobs, missing.count)]
            cursor += batch.count
            var pending = Set(batch.map { $0.change.id }).subtracting(live)
            if !pending.isEmpty {
                try await pending.subtract(corpus.indexedSourceIDs(among: pending))
            }
            let kept = batch.filter { pending.contains($0.change.id) }
            let enqueueChunk = 1024
            var offset = 0
            while offset < kept.count {
                let end = min(offset + enqueueChunk, kept.count)
                try await corpus.enqueueChangeBatch(Array(kept[offset..<end]))
                offset = end
            }
            enqueued += kept.count
            GLKLog.kit.info(
                "reindexMissing: enqueued \(kept.count, privacy: .public) drawers on the encode stream for estate \(handle.estateUUID, privacy: .public) (\(sweep.scanned, privacy: .public) scanned, \(sweep.indexedCount, privacy: .public) already indexed at sweep time, \(sweep.alreadyQueued, privacy: .public) skipped at sweep time and \(batch.count - kept.count, privacy: .public) in this pass: job already live or indexed since the sweep)")

            try await afterPass(corpus)
        }

        try requireStillOpen(handle, corpus: corpus)
        if let among {
            try await estate.rollupRoomsForDrawers(Array(among))
        } else {
            try await estate.rollupAllMerkleRoots(now: now)
        }
        return (enqueued, missing.count, sweep.indexedCount)
    }

    private func requireStillOpen(_ handle: EstateHandle, corpus: CorpusContentEngine) throws {
        _ = try estate(for: handle)
        guard corpusKits[handle] === corpus else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
    }
}
