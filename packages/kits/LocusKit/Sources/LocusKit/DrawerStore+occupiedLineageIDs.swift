// DrawerStore+occupiedLineageIDs.swift
//
// `occupiedLineageIDs`: Which of `lineageIDs` the estate already carries, found by indexed lookup
// of just those lineages — never a scan of the estate.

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
    /// Which of `lineageIDs` the estate already carries, found by indexed
    /// lookup of just those lineages — never a scan of the estate.
    ///
    /// A lineage is occupied when ANY `drawers` row carries it: live,
    /// withdrawn, erased (`tombstonedAt` set) or an absorbed constituent, at
    /// every trust and sensitivity level, whatever its bitmaps say. Reusing
    /// any existing lineage would put two records under one identity, so no
    /// row state exempts it.
    ///
    /// Cost is O(rows carrying the asked lineages): `lineageID` is indexed
    /// (`idx_drawers_lineageID`), the ids go in `IN (...)` lists of at most
    /// `InList.chunkSize` bound values per statement, and only the
    /// `lineageID` column leaves storage — no content, no bitmaps, no
    /// hydration, no row limit that could truncate the answer.
    ///
    /// Each lineage is asked in both spellings (`UUID.uuidString`, upper
    /// case, as this port writes it, and lower case, as the Rust port
    /// writes it) because the column is compared as text and an estate may
    /// have been built by either port; rows are matched back by parsed
    /// `UUID`, never by spelling. Rows whose `lineageID` is not a valid
    /// UUID are skipped.
    ///
    /// - Parameter lineageIDs: the lineages to look up; repeats are harmless.
    /// - Returns: the occupied subset and how many rows storage returned
    ///   (the test seam proving the read is O(asked lineages)).
    public func occupiedLineageIDs(among lineageIDs: [UUID]) async throws -> LineageOccupancy {
        let lineageColumn = Column(table: "drawers", name: "lineageID")
        let spellings = Self.lineageSpellings(lineageIDs)
        var occupied = Set<UUID>()
        var rowsRead = 0
        for chunk in InList.chunks(spellings) {
            let (rows, _) = try await storage.rowStore.querySkipCorrupt(
                table: "drawers",
                where: InList.predicate(column: lineageColumn, chunk: chunk, extra: nil),
                orderBy: [], limit: nil, offset: nil,
                columns: ["lineageID"])
            rowsRead += rows.count
            for row in rows {
                guard case .text(let raw) = row["lineageID"],
                      let uuid = UUID(uuidString: raw) else { continue }
                occupied.insert(uuid)
            }
        }
        return LineageOccupancy(lineageIDs: occupied, rowsRead: rowsRead)
    }
}
