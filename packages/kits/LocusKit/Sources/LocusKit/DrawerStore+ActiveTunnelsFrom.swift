// DrawerStore+ActiveTunnelsFrom.swift
//
// Active tunnels from one drawer or a batch of drawers.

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
    /// Active non-tombstoned tunnels whose `sourceDrawerId` matches `drawerId`.
    ///
    /// Pushes three predicates into SQL so that SQLite evaluates them before
    /// any row is decoded into a Swift `Tunnel`:
    ///   • `sourceDrawerId IN (spellings)`  (the primary filter)
    ///   • `tombstonedAt IS NULL`       (hard-delete guard)
    ///   • `(operationalBitmap & activeMask) = 0`  (lifecycle active + not retired)
    ///
    /// The read names every TunnelKind first (`everyTunnelKind`) so SQLite
    /// seeks the compound `idx_tunnels_kind_source_drawer` index on
    /// `(kind_id, sourceDrawerId)`; with `sourceDrawerId` alone the planner
    /// would scan the whole table.
    ///
    /// Callers that need the full sensitivity gate (`adjectiveSensitivity.isBulkExportable`)
    /// apply it in memory on the returned slice, which is small.
    public func activeTunnelsFrom(drawerId: String) async throws -> [Tunnel] {
        // Bitmap mask covering lifecycle (bits 3–5) and the retired flag (bit 13).
        // Both fields must be 0 for an active, non-retired tunnel.
        let activeMask: Int64 = 0x38 | Tunnel.isRetiredBit
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                Self.everyTunnelKind,
                .idEq(Column(table: "tunnels", name: "sourceDrawerId"), drawerId),
                .isNull(Column(table: "tunnels", name: "tombstonedAt")),
                .bitwiseEq(Column(table: "tunnels", name: "operationalBitmap"),
                           expected: 0,
                           mask: activeMask),
            ]),
            orderBy: [OrderClause(
                column: Column(table: "tunnels", name: "filedAt"),
                direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.filter { LocusID.key(Self.string($0["sourceDrawerId"])).utf8.elementsEqual(LocusID.key(drawerId).utf8) }
            .map(Self.tunnelFromRow).sorted(by: Self.tunnelReadOrder)
    }

    /// Active non-tombstoned tunnels whose `sourceDrawerId` is any of
    /// `drawerIds`, grouped by the first caller spelling of each source
    /// identity. Each group is in `filedAt`, then id ascending order, like
    /// `activeTunnelsFrom(drawerId:)`. Sources without active tunnels are absent.
    /// The result's String keys cannot distinguish canonically equivalent
    /// non-UUID texts, even though the internal identity join compares bytes.
    ///
    /// One query per `batchedSourceChunk` expanded spellings instead of one per source:
    /// the unionBest graph lane walks up to `frontierK` anchors per recall,
    /// and a round trip per anchor was 42% of one search on a 13,817-session
    /// estate (call-stack sample). Every kind is named first
    /// (`everyTunnelKind`) and the sources follow as an OR of equalities, so
    /// SQLite serves it from `idx_tunnels_kind_source_drawer` on
    /// `(kind_id, sourceDrawerId)`; the tombstone and bitmap predicates are
    /// the single-source read's.
    public func activeTunnelsFrom(drawerIds: [String]) async throws -> [String: [Tunnel]] {
        guard !drawerIds.isEmpty else { return [:] }
        // A UUID requested twice belongs to its first caller spelling. Data
        // keeps distinct non-UUID byte identities separate in this join.
        var callers: [Data: String] = [:]
        for id in drawerIds {
            let key = Data(LocusID.key(id).utf8)
            if callers[key] == nil { callers[key] = id }
        }
        let expanded = LocusID.spellings(drawerIds)
        let activeMask: Int64 = 0x38 | Tunnel.isRetiredBit
        let source = Column(table: "tunnels", name: "sourceDrawerId")
        var byID: [Data: Tunnel] = [:]
        var start = 0
        while start < expanded.count {
            let end = min(start + Self.batchedSourceChunk, expanded.count)
            let chunk = expanded[start..<end]
            start = end
            let rows = try await storage.rowStore.query(
                table: "tunnels",
                where: .and([
                    Self.everyTunnelKind,
                    .or(chunk.map { StoragePredicate.eq(source, .text($0)) }),
                    .isNull(Column(table: "tunnels", name: "tombstonedAt")),
                    .bitwiseEq(Column(table: "tunnels", name: "operationalBitmap"),
                               expected: 0, mask: activeMask),
                ]), orderBy: [], limit: nil, offset: nil)
            for tunnel in try rows.map(Self.tunnelFromRow) {
                guard let sourceID = tunnel.sourceDrawerId,
                      callers[Data(LocusID.key(sourceID).utf8)] != nil else { continue }
                byID[Data(tunnel.id.utf8)] = tunnel
            }
        }
        var grouped: [String: [Tunnel]] = [:]
        for tunnel in byID.values.sorted(by: Self.tunnelReadOrder) {
            guard let sourceID = tunnel.sourceDrawerId,
                  let caller = callers[Data(LocusID.key(sourceID).utf8)] else { continue }
            grouped[caller, default: []].append(tunnel)
        }
        return grouped
    }
}
