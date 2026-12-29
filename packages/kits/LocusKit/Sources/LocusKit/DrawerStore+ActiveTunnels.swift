// DrawerStore+ActiveTunnels.swift
//
// `activeTunnels` with filters: the batched read by kind, drawer and direction.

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
    /// Active tunnels of any kind in `kinds` with a drawer endpoint in
    /// `drawerIds` on the side `direction` names, in one batched read.
    ///
    /// Active means not tombstoned, lifecycle `.active` (bits 3–5 of
    /// `operationalBitmap` zero) and not retired (bit 13 clear); all three
    /// are SQL predicates. The kind term leads so the compound
    /// `idx_tunnels_kind_source_drawer` / `idx_tunnels_kind_target_drawer`
    /// indexes on `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)`
    /// serve it. Drawer ids go as an OR of equalities, `batchedSourceChunk`
    /// per query. `.both` is two index-served queries per chunk, one per
    /// endpoint column, never an OR across the two columns (which cannot
    /// seek either compound index). A tunnel read more than once (both ends
    /// matched, or ends in two chunks) appears once.
    ///
    /// Drawer ids compare case-insensitively (spec B-11b): each requested id
    /// is expanded by `LocusID.spellings`, with explicit lower/uppercase probes
    /// for B-11b's non-UUID case folding as well. Ordinary shared lookups keep
    /// non-UUID text byte-exact. Returned endpoints retain their stored text.
    ///
    /// Order: `filedAt` ascending, then tunnel id ascending, across the
    /// whole result (the chunks are separate queries, so the order is applied
    /// after they are merged). Empty `kinds` or `drawerIds` reads nothing.
    public func activeTunnels(
        kinds: Set<TunnelKind>,
        touching requestedIds: [String],
        direction: TunnelReadDirection
    ) async throws -> [Tunnel] {
        guard !kinds.isEmpty, !requestedIds.isEmpty else { return [] }
        // B-11b additionally folds non-UUID endpoint case; the shared union
        // still owns expansion and byte de-duplication, including exact input.
        let drawerIds = LocusID.spellings(requestedIds + requestedIds.flatMap { [$0.lowercased(), $0.uppercased()] })
        let requestedKeys = Set(drawerIds.map { Data(LocusID.key($0).utf8) })
        let activeMask: Int64 = 0x38 | Tunnel.isRetiredBit
        // Sorted so one kind set always compiles to one statement.
        let kindTerm: StoragePredicate = .or(kinds.sorted { $0.rawValue < $1.rawValue }.map {
            .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64($0.rawValue)))
        })
        let endpointColumns: [String]
        switch direction {
        case .outgoing: endpointColumns = ["sourceDrawerId"]
        case .incoming: endpointColumns = ["targetDrawerId"]
        case .both: endpointColumns = ["sourceDrawerId", "targetDrawerId"]
        }
        var byID: [Data: Tunnel] = [:]
        var start = 0
        while start < drawerIds.count {
            let end = min(start + Self.batchedSourceChunk, drawerIds.count)
            let chunk = drawerIds[start..<end]
            start = end
            for name in endpointColumns {
                let endpoint = Column(table: "tunnels", name: name)
                let rows = try await storage.rowStore.query(
                    table: "tunnels",
                    where: .and([
                        kindTerm,
                        .or(chunk.map { StoragePredicate.eq(endpoint, .text($0)) }),
                        .isNull(Column(table: "tunnels", name: "tombstonedAt")),
                        .bitwiseEq(Column(table: "tunnels", name: "operationalBitmap"),
                                   expected: 0,
                                   mask: activeMask),
                    ]),
                    orderBy: [],
                    limit: nil,
                    offset: nil
                )
                for row in rows where requestedKeys.contains(Data(LocusID.key(Self.string(row[name])).utf8)) {
                    let tunnel = try Self.tunnelFromRow(row)
                    byID[Data(tunnel.id.utf8)] = tunnel
                }
            }
        }
        return byID.values.sorted(by: Self.tunnelReadOrder)
    }
}
