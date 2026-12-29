// DrawerStore+allActiveTunnels.swift
//
// `allActiveTunnels`: All confirmed-active, non-retired tunnels estate-wide, ordered by filedAt.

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
    /// All confirmed-active, non-retired tunnels estate-wide, ordered by filedAt.
    ///
    /// Returns only tunnels where `lifecycle == .active` (bits 3–5 = 0) AND
    /// `isRetired == false` (bit 13 clear). Proposed, withdrawn, and superseded
    /// tunnels are excluded so that MCP disclosure paths and the OMEGA dreaming
    /// pipeline see only confirmed edges. Full history (all lifecycle states,
    /// including retired tunnels) remains reachable via `allTunnels()`.
    ///
    /// The lifecycle filter applies as well as the retirement bit: OMEGA must not
    /// retire a proposed tunnel that has not been confirmed, and MCP clients must
    /// not see unconfirmed edges as live connections.
    public func allActiveTunnels() async throws -> [Tunnel] {
        // Push both the lifecycle (bits 3–5 = 0) and the retirement (bit 13 = 0)
        // filters into SQL. `bitwiseEq` compiles to ("operationalBitmap" & mask) = 0,
        // which is evaluated inside SQLite — no rows are hydrated that fail either
        // condition. `tombstonedAt IS NULL` is the hard-delete guard, matching
        // what `allTunnels` applies.
        //
        // Bit constants per TunnelOperational.swift layout:
        //   bits 3–5 = TunnelLifecycle; `.active` rawValue 0 → all three bits clear
        //   bit   13 = is_retired flag (Tunnel.isRetiredBit)
        let lifecycleMask: Int64 = 0x38         // bits 3–5
        let retiredBit: Int64 = Tunnel.isRetiredBit // bit 13
        let activeMask: Int64 = lifecycleMask | retiredBit
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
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
        return try rows.map(Self.tunnelFromRow)
    }
}
