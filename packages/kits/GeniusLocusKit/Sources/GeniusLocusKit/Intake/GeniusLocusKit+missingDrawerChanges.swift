import CorpusKit
import EideticLib
import Foundation
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

public extension GeniusLocusKit {
    /// The drawers that still need an encode job, as change references.
    ///
    /// A drawer is returned only when it is active, has content, has no index
    /// state, and has no pending or claimed job on the encode stream: a drawer
    /// that already has a live job is not queued a second time.
    ///
    /// `among`, when given, is the set of drawer IDs the caller is responsible
    /// for (an import call passes the IDs it wrote or found present, so it
    /// never queues drawers that belong to another call). A scoped sweep looks
    /// those IDs up directly: drawer rows by ID and index state by ID, both in
    /// chunked indexed reads, so its cost is the size of `among` and never the
    /// size of the estate. nil walks every active drawer in bounded pages
    /// against one indexed-IDs snapshot.
    ///
    /// - Parameter now: The write instant used for every returned enqueue tuple.
    /// - Returns: the change references paired with the operation's write instant,
    ///   the number of drawer rows read, the number of live indexed sources in
    ///   the corpus, and how many otherwise-missing drawers were skipped
    ///   because a live job covers them.
    func missingDrawerChanges(
        corpus: CorpusContentEngine,
        estate: Estate,
        among: Set<String>?,
        now: Date
    ) async throws -> (
        changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)],
        scanned: Int, indexedCount: Int, alreadyQueued: Int
    ) {
        // The live-job frontier is read once per sweep (its cost is the size of
        // the pending plus claimed jobs, not of the estate).
        let liveIDs = try await corpus.liveEncodeContentIDs()
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        var scanned = 0
        var alreadyQueued = 0

        /// One page of drawers judged against the index and the live frontier.
        /// `indexedIDs` must cover every ID in `page`.
        func collect(_ page: [Drawer], indexedIDs: Set<String>) {
            for drawer in page {
                guard !drawer.content.isEmpty else { continue }          // nothing to encode
                guard !indexedIDs.contains(drawer.id) else { continue }  // already indexed (idempotent)
                guard !liveIDs.contains(drawer.id) else {                // a job already covers it
                    alreadyQueued += 1
                    continue
                }
                // Collect CHANGE REFERENCES
                // (id/revision/digest), never text — the drain resolves the
                // current content at work time.
                changes.append((
                    change: .upsert(
                        id: drawer.id,
                        revision: 1,
                        digest: CorpusContentDigest.digest(drawer.content)),
                    cursor: nil,
                    writeInstant: now))
            }
        }

        if let among {
            // Scoped: sorted so the result follows the same id order as the
            // unscoped walk. Rows are read `reindexScanPageSize` IDs at a time
            // to bound how many content bodies are resident at once.
            let ids = among.sorted()
            var start = 0
            while start < ids.count {
                let end = min(start + Self.reindexScanPageSize, ids.count)
                let slice = Array(ids[start..<end])
                start = end
                // `getDrawers(ids:)` returns tombstoned rows unfiltered; the
                // unscoped walk never sees them, so drop them here.
                let page = try await estate.getDrawers(ids: slice)
                    .filter { $0.tombstonedAt == nil }
                    .sorted { $0.id < $1.id }
                scanned += page.count
                let indexedIDs = try await corpus.indexedSourceIDs(among: Set(page.map(\.id)))
                collect(page, indexedIDs: indexedIDs)
            }
            return (changes, scanned, try await corpus.count(), alreadyQueued)
        }

        // Unscoped: one indexed-IDs snapshot, not re-fetched per page: the
        // missing set is determined once, up front, and later passes only
        // enqueue slices of that list.
        let indexedIDs = try await corpus.indexedSourceIDs()
        var cursor: String?
        while true {
            let page = try await estate.activeDrawersAfter(id: cursor, limit: Self.reindexScanPageSize)
            if page.isEmpty { break }
            cursor = page.last?.id
            scanned += page.count
            collect(page, indexedIDs: indexedIDs)
            if page.count < Self.reindexScanPageSize { break }  // partial page: table exhausted
        }
        return (changes, scanned, indexedIDs.count, alreadyQueued)
    }
}
