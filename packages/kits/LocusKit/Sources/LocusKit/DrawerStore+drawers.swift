// DrawerStore+drawers.swift
//
// `drawers`: Every drawer row, fully hydrated, that carries one of `lineageIDs`: live, withdrawn,
// erased or absorbed rows alike, so a caller sees the state of each row and decides for itself.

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
    /// Every drawer row, fully hydrated, that carries one of `lineageIDs`:
    /// live, withdrawn, erased or absorbed rows alike, so a caller sees the
    /// state of each row and decides for itself. The resumable JSON import
    /// reads the rows of lineages `occupiedLineageIDs(among:)` reported, to
    /// tell a record already imported unchanged from one that diverged.
    ///
    /// Cost is O(rows carrying the asked lineages), by the same indexed
    /// `IN (...)` chunks as `occupiedLineageIDs(among:)`; unlike it, the
    /// rows are hydrated (content included), so callers ask for the
    /// lineages `occupiedLineageIDs(among:)` found, in bounded slices, never
    /// for the whole estate.
    ///
    /// Rows come back in unspecified order; a lineage can carry more than
    /// one row (a superseded chain). Rows that fail to decode are skipped
    /// the way every resilient scan skips them.
    public func drawers(carryingLineages lineageIDs: [UUID]) async throws -> [Drawer] {
        let lineageColumn = Column(table: "drawers", name: "lineageID")
        var drawers: [Drawer] = []
        for chunk in InList.chunks(Self.lineageSpellings(lineageIDs)) {
            let (rows, _) = try await storage.rowStore.querySkipCorrupt(
                table: "drawers",
                where: InList.predicate(column: lineageColumn, chunk: chunk, extra: nil),
                orderBy: [], limit: nil, offset: nil,
                columns: nil)
            drawers.append(contentsOf: try decodeDrawerRowsResilient(
                rows, scan: "drawers(carryingLineages:)"))
        }
        return drawers
    }
}
