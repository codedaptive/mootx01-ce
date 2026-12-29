// DrawerStore+liveDrawerRows.swift
//
// `liveDrawerRows`: the live drawer rows under a set of parents, in the room read order.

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
    /// The non-tombstoned drawer rows filed under any of `parents` (rooms and
    /// the chests under them, ADR-026), in the room read's order:
    /// `eventTime`, then `content`, then `id` (LOCUSKIT_SPEC 3.21.0).
    ///
    /// Content is the first tie key because it is identical across
    /// same-data builds, where ids are minted fresh per build. `id` is the
    /// last key, between rows equal on event time and content; without it
    /// those rows would come back in backend insertion order.
    ///
    /// Ids compare case-insensitively (ASCII lower case, then UTF-8 bytes),
    /// with the stored bytes deciding only between two spellings of one id.
    /// Swift stores ids upper case and the Rust port lower case, and a store
    /// can hold both (LOCUSKIT_SPEC § ID binding), so both ports return the
    /// same sequence for the same rows. SQL cannot fold case in an
    /// `OrderClause`, so the statement orders by the stored bytes (the
    /// case-insensitive order whenever the store holds one spelling) and every
    /// read is then sorted in memory by `rowPrecedesInRoomReadOrder`, which
    /// also merges the chunks below.
    ///
    /// A subtree holds one container per `ChestPlacement.fill` drawers, so a
    /// very large wing can name more parents than one statement binds. Then
    /// the parents are read `InList.chunkSize` per statement and the rows
    /// are merged into the same order in memory.
    func liveDrawerRows(parentedBy parents: [TypedValue]) async throws -> [StorageRow] {
        let parent = Column(table: "drawers", name: "parent_node_id")
        let live = StoragePredicate.isNull(Column(table: "drawers", name: "tombstonedAt"))
        let order = [
            OrderClause(column: Column(table: "drawers", name: "eventTime"), direction: .ascending),
            OrderClause(column: Column(table: "drawers", name: "content"), direction: .ascending),
            OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending),
        ]
        var rows: [StorageRow] = []
        for chunk in InList.chunks(parents) {
            let (part, _) = try await storage.rowStore.querySkipCorrupt(
                table: "drawers",
                where: InList.predicate(column: parent, chunk: chunk, extra: live),
                orderBy: order, limit: nil, offset: nil, columns: nil)
            rows += part
        }
        // Always sorted in memory: the id key folds case, which the SQL order
        // above cannot, and the same pass merges the chunks of a large wing.
        rows.sort { Self.rowPrecedesInRoomReadOrder($0, $1) }
        return rows
    }
}
