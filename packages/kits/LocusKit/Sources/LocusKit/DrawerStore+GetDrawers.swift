// DrawerStore+GetDrawers.swift
//
// Drawer reads by id, at full or structured hydration.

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
    /// Batch by-id load. Returns every physical drawer whose id is in the
    /// shared spelling union of `ids`, once per stored id, ordered by the first
    /// caller and its exact/uppercase/lowercase spelling priority.
    /// Missing ids are omitted. This is the O(candidates) hydration path for
    /// recall: indexed `WHERE id IN (...)` chunks load the frontier rather than
    /// scanning the estate. Row decoding mirrors `getDrawer(id:)`, but a batch
    /// can return multiple physical UUID spellings where a single read chooses
    /// one copy. Like `getDrawer`, it does NOT filter tombstoned rows; callers
    /// that need a liveness guard apply it on the returned drawers.
    ///
    /// SQLite caps a single statement at SQLITE_MAX_VARIABLE_NUMBER bound
    /// parameters (999 on the conservative pre-3.32 default). The id set is
    /// chunked below that ceiling so an arbitrarily large frontier still
    /// resolves in a bounded number of queries. An empty `ids` returns `[]`
    /// without touching storage.
    public func getDrawers(ids: [String]) async throws -> [Drawer] {
        // The bare signature is the full-hydration path: it reads every
        // column, content blob included. Callers that pass no hydration
        // level resolve here.
        try await getDrawers(ids: ids, hydrationLevel: .full)
    }

    /// Batch by-id load at a chosen hydration level — the dense-first candidate
    /// pool path. At `.structured`/`.bitmapOnly` the query PROJECTS away the
    /// `content` column, so the blob is never read from storage; the returned
    /// drawers carry `content == ""` and every structured/bitmap/lattice column
    /// intact (the dense signal the higher lanes select on). At `.full` it reads
    /// every column, identical to `getDrawers(ids:)`. Chunking, de-duplication,
    /// and the no-tombstone-filter contract match `getDrawers(ids:)` exactly.
    public func getDrawers(ids: [String], hydrationLevel: HydrationLevel) async throws -> [Drawer] {
        if ids.isEmpty { return [] }
        // No-blob projection for the structured/bitmap tiers; full read for
        // `.full`. The projection omits `content`, which is the entire point of
        // the dense-first pool load.
        let columns: [String]?
        switch hydrationLevel {
        case .structured, .bitmapOnly:
            columns = Self.structuredDrawerColumns
        case .full:
            columns = nil
        }
        // Expand and byte-deduplicate before chunking the bound values.
        let unique = LocusID.spellings(ids)
        // Stay strictly below the 999-variable SQLite ceiling. 900 leaves
        // headroom for any wrapping predicate a future caller might add.
        let chunkSize = 900
        var result: [Drawer] = []
        var seen = Set<Data>()
        // The shared union already follows first-caller spelling priority.
        // Apply it after merging chunks so singleton batch adapters choose
        // the same physical copy as getDrawer, without dropping other copies.
        let priority = Dictionary(uniqueKeysWithValues: unique.enumerated().map { (Data($0.element.utf8), $0.offset) })
        result.reserveCapacity(unique.count)
        var index = 0
        while index < unique.count {
            let end = min(index + chunkSize, unique.count)
            let chunk = unique[index..<end]
            let values = chunk.map { TypedValue.text($0) }
            let idColumn = Column(table: "drawers", name: "id")
            let rows = try await storage.rowStore.query(
                table: "drawers",
                where: .in(idColumn, values),
                orderBy: [], limit: nil, offset: nil, columns: columns
            )
            result.append(contentsOf: try decodeDrawerRows(rows.filter { row in
                let bytes = Data(Self.string(row["id"]).utf8)
                return priority[bytes] != nil && seen.insert(bytes).inserted
            }))
            index = end
        }
        return result.sorted {
            priority[Data($0.id.utf8), default: unique.count] < priority[Data($1.id.utf8), default: unique.count]
        }
    }
}
