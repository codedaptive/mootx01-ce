import Foundation

extension RecallStream {
    public struct AsyncIterator: AsyncIteratorProtocol {
        private let allRows: [Drawer]
        private let pageSize: Int
        private let hydrationLevel: HydrationLevel
        private var offset = 0
        private var pageIndex = 0
        private var exhausted = false

        init(rows: [Drawer], pageSize: Int, hydrationLevel: HydrationLevel) {
            self.allRows = rows
            self.pageSize = pageSize
            self.hydrationLevel = hydrationLevel
        }

        public mutating func next() async -> RecallPage? {
            guard !exhausted else { return nil }
            // Empty corpus is emitted as a single final page with
            // `rows.isEmpty` and `isLast == true` — callers can run
            // a uniform `for await` loop without special-casing the
            // zero-row corpus.
            // `Swift.min` — same shadowing reason as the `Swift.max`
            // call in the RecallStream initializer (RecallStream.swift).
            let end = Swift.min(offset + pageSize, allRows.count)
            let slice = Array(allRows[offset..<end]).map(hydrate)
            let isLast = end >= allRows.count
            let page = RecallPage(rows: slice, pageIndex: pageIndex, isLast: isLast)
            offset = end
            pageIndex += 1
            if isLast { exhausted = true }
            return page
        }

        /// Apply `hydrationLevel` to a row. `.bitmapOnly` rebuilds the
        /// `Drawer` with `content = ""` while preserving every other
        /// field (notably the bitmap columns — adjective, operational,
        /// provenance — which are the entire point of this tier).
        /// `.structured` and `.full` pass the row through unchanged.
        private func hydrate(_ d: Drawer) -> Drawer {
            switch hydrationLevel {
            case .bitmapOnly:
                return Drawer(
                    id: d.id,
                    content: "",
                    parentNodeId: d.parentNodeId,
                    sourceFile: d.sourceFile,
                    chunkIndex: d.chunkIndex,
                    addedBy: d.addedBy,
                    filedAt: d.filedAt,
                    // Preserve eventTime: bitmapOnly hydration must not
                    // collapse the event clock onto filedAt.
                    eventTime: d.eventTime,
                    embeddingModelID: d.embeddingModelID,
                    tombstonedAt: d.tombstonedAt,
                    removedByBatch: d.removedByBatch,
                    provenance: d.provenance,
                    adjectiveBitmap: d.adjectiveBitmap,
                    operationalBitmap: d.operationalBitmap,
                    lineageID: d.lineageID,
                    udcCode: d.udcCode,
                    udcFacets: d.udcFacets,
                    wikidataQID: d.wikidataQID,
                    wikidataQidsSecondary: d.wikidataQidsSecondary
                )
            case .structured, .full:
                return d
            }
        }
    }
}
