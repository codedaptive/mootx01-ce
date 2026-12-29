// RecallStream.swift
//
// The paged async sequence `hybridRecall` (HybridRecall.swift) returns.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// Paged async sequence of MMR-reranked drawers. NeuronKit's own
/// paging type, distinct from `LocusKit.RecallStream`. Each emitted
/// `Page` carries `rows`, `pageIndex` (zero-based), `isLast` (true
/// only on the final page), and the span hits of its rows, by drawer id.
/// Even an empty result emits one page with
/// `rows.isEmpty` and `isLast == true` so callers can run a uniform
/// `for await` loop without special-casing the zero-row outcome.
public struct RecallStream: AsyncSequence, Sendable {
    public typealias Element = Page

    /// One page of recall results. Spec C-8 — the reranked
    /// L₄ is paged into the stream, each page with the span hits of
    /// its rows. Equality compares the span hits too.
    public struct Page: Sendable, Equatable {
        public let rows: [Drawer]
        public let pageIndex: Int
        public let isLast: Bool
        private let spanHits: [RowID: SpanRerankHit]

        /// - Parameter spanHits: GLK span hits by drawer id, for this
        ///   page's rows only. A row with no entry has no span hit.
        public init(rows: [Drawer], pageIndex: Int, isLast: Bool, spanHits: [RowID: SpanRerankHit] = [:]) {
            self.rows = rows
            self.pageIndex = pageIndex
            self.isLast = isLast
            self.spanHits = spanHits
        }

        /// The GLK span hit recorded for `row`, by its id. `nil` for a row
        /// only the frame lane returned, for every row when no scored lane
        /// ran, for a scored hit the evidence gate dropped, for a span only a
        /// later duplicate hit of the same drawer carried (the first hit per
        /// drawer id is the one recorded), and for a scored hit with no span;
        /// whether a hit has a span is GLK's span stage's call.
        public func spanHit(for row: Drawer) -> SpanRerankHit? {
            spanHits[row.id]
        }
    }

    private let rows: [Drawer]
    private let pageSize: Int
    private let spanHits: [RowID: SpanRerankHit]

    /// - Parameter spanHits: The scored lane's span hits by drawer id;
    ///   each page receives the entries for its own rows.
    internal init(rows: [Drawer], pageSize: Int, spanHits: [RowID: SpanRerankHit] = [:]) {
        self.rows = rows
        self.spanHits = spanHits
        // Page size below 1 would loop forever or emit zero-row pages
        // with `isLast == false`. Clamp to keep the invariant that
        // every emitted page either makes progress or is the last.
        self.pageSize = Swift.max(1, pageSize)
    }

    public func makeAsyncIterator() -> AsyncIterator {
        AsyncIterator(rows: rows, pageSize: pageSize, spanHits: spanHits)
    }

    public struct AsyncIterator: AsyncIteratorProtocol {
        private let allRows: [Drawer]
        private let pageSize: Int
        private let spanHits: [RowID: SpanRerankHit]
        private var offset = 0
        private var pageIndex = 0
        private var exhausted = false

        init(rows: [Drawer], pageSize: Int, spanHits: [RowID: SpanRerankHit]) {
            self.allRows = rows
            self.pageSize = pageSize
            self.spanHits = spanHits
        }

        public mutating func next() async -> Page? {
            guard !exhausted else { return nil }
            let end = Swift.min(offset + pageSize, allRows.count)
            let slice = Array(allRows[offset..<end])
            let isLast = end >= allRows.count
            let page = Page(rows: slice, pageIndex: pageIndex, isLast: isLast,
                            spanHits: spanHits.filter { id, _ in slice.contains { $0.id == id } })
            offset = end
            pageIndex += 1
            if isLast { exhausted = true }
            return page
        }
    }
}
