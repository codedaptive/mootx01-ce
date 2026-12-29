// DrawerStore+ActiveCorpusContentIDs.swift
//
// `activeCorpusContentIDs` and `foldTiedIDRuns`, the tied-id fold it reads by.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Active, non-dataset drawer IDs in deterministic training order:
    /// `filedAt`, then `content`, then `id` compared with ASCII case folded and
    /// then by its stored bytes, the order the unbounded intake list
    /// (GeniusLocusKit `LocusDrawerCorpusContentSource.activeContentIDs()`)
    /// uses, so this read is always a prefix of it. The filter, ordering,
    /// projection, and limit all execute in storage so a retraining budget
    /// probe never loads document bodies or enumerates the full estate before
    /// applying its cap.
    ///
    /// An `OrderClause` cannot fold case, so the ids are read twice, id
    /// ascending and id descending, and `foldTiedIDRuns` re-sorts the runs of
    /// rows equal on filedAt and content. A run the limit cuts is read further
    /// (the limit doubles) until it is whole; still ids only.
    public func activeCorpusContentIDs(limit: Int) async throws -> [String] {
        guard limit > 0 else { return [] }
        let id = Column(table: "drawers", name: "id")
        let filedAt = Column(table: "drawers", name: "filedAt")
        let content = Column(table: "drawers", name: "content")
        let operational = Column(table: "drawers", name: "operationalBitmap")
        let embeddingModelID = Column(table: "drawers", name: "embeddingModelID")
        let contentKindMask: Int64 = 0xFC0
        let datasetKind = Int64(ContentKind.dataset.rawValue) << 6
        let predicate = StoragePredicate.all([
            .isNull(Column(table: "drawers", name: "tombstonedAt")),
            .neq(content, .text("")),
            .not(.bitwiseEq(operational, expected: datasetKind, mask: contentKindMask)),
            .neq(embeddingModelID, .text(datasetHandleEmbeddingModelID)),
        ])
        // One id-only page: (filedAt, content) ascending, then id in the
        // given direction, at most `rowLimit` rows.
        func page(_ idDirection: OrderDirection, _ rowLimit: Int) async throws -> [String] {
            let (rows, _) = try await storage.rowStore.querySkipCorrupt(
                table: "drawers",
                where: predicate,
                orderBy: [
                    OrderClause(column: filedAt, direction: .ascending),
                    OrderClause(column: content, direction: .ascending),
                    OrderClause(column: id, direction: idDirection),
                ],
                limit: rowLimit,
                offset: nil,
                columns: ["id"]
            )
            return rows.map { Self.string($0["id"]) }
        }
        var fetch = limit
        while true {
            let ascending = try await page(.ascending, fetch)
            let descending = try await page(.descending, fetch)
            // Short of `fetch` rows: the read reached the end, every run is whole.
            let whole = ascending.count < fetch
            if let ids = Self.foldTiedIDRuns(ascending: ascending, descending: descending, whole: whole) {
                return Array(ids.prefix(limit))
            }
            // The last run continues past `fetch` rows: read further until it
            // is whole. Ids only, so the extra read stays cheap.
            fetch = fetch.multipliedReportingOverflow(by: 2).overflow ? Int.max : fetch * 2
        }
    }

    /// Re-sorts the runs of tied rows in an id-only read by the folded id key
    /// (ASCII lower case, then UTF-8 bytes; the room read's id key).
    ///
    /// `ascending` and `descending` are the same read, ordered by (filedAt,
    /// content) then id ascending and id descending, cut at the same row
    /// count. Rows equal on filedAt and content form a run that holds the same
    /// positions in both reads, in reverse id order; rows in different runs
    /// keep their order. So the shortest stretch from a run's start where both
    /// reads hold the same ids is exactly that run: a shorter stretch holds the
    /// run's byte-smallest ids in one read and its byte-largest in the other.
    /// Each run is sorted by the folded id key and the runs are joined in order.
    ///
    /// A last run that does not close was cut by the row limit, and its
    /// members past the limit may fold ahead of those inside it: the result is
    /// `nil` and the caller reads further. With `whole` (the read returned
    /// fewer rows than its limit) the reads reached the end, so a stretch that
    /// does not close can only come from a write landing between the two
    /// reads; it is then sorted as one run rather than refused. Such a write
    /// can also move a run boundary when the reads did not reach the end, so
    /// that one call may return a misordered prefix; nothing fails. Ids are
    /// compared by their UTF-8 bytes, never `String ==`.
    static func foldTiedIDRuns(ascending: [String], descending: [String], whole: Bool) -> [String]? {
        let n = min(ascending.count, descending.count)
        var out: [String] = []
        out.reserveCapacity(ascending.count)
        var start = 0
        while start < n {
            // Net count per id over the stretch: +1 for the ascending read, -1
            // for the descending read. The stretch closes when every count is
            // 0. Keyed by the UTF-8 bytes so Unicode-equivalent spellings stay
            // distinct.
            var net: [[UInt8]: Int] = [:]
            var open = 0
            var end = start
            while end < n {
                for (id, delta) in [(ascending[end], 1), (descending[end], -1)] {
                    let key = Array(id.utf8)
                    let before = net[key, default: 0]
                    let after = before + delta
                    net[key] = after
                    if before == 0 { open += 1 } else if after == 0 { open -= 1 }
                }
                end += 1
                if open == 0 { break }
            }
            if open != 0 && !whole { return nil }
            out += ascending[start..<end].sorted { Self.idPrecedesFolded($0, $1) }
            start = end
        }
        // Rows past `n` exist only when a write landed between the two reads.
        out += ascending[n...]
        return out
    }
}
