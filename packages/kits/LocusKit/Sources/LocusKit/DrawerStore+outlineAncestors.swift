// DrawerStore+outlineAncestors.swift
//
// `outlineAncestors`: Walk parent edges from `drawerId` to the outline root.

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
    /// Walk parent edges from `drawerId` to the outline root.
    /// Returns the ancestor chain ordered root-first (deepest
    /// ancestor at index 0, `drawerId` is NOT included).
    /// Each step is a single point lookup on (sourceDrawerId,
    /// kind_id=parent) — not a recursive subtree scan.
    /// Terminates when no parent tunnel exists (the root).
    /// Guards against cycles with a depth ceiling of 256.
    public func outlineAncestors(of drawerId: String) async throws -> [String] {
        var ancestors: [String] = []
        var current = drawerId
        let maxDepth = 256
        while ancestors.count < maxDepth {
            let rows = try await storage.rowStore.query(
                table: "tunnels",
                where: .and([
                    .eq(Column(table: "tunnels", name: "kind_id"),
                         .int(Int64(TunnelKind.parent.rawValue))),
                    .idEq(Column(table: "tunnels", name: "sourceDrawerId"), current),
                    .isNull(Column(table: "tunnels", name: "tombstonedAt"))
                ]),
                orderBy: [],
                limit: nil, offset: nil
            )
            guard let row = LocusID.preferredRow(rows, column: "sourceDrawerId", id: current) else { break }
            let tunnel = try Self.tunnelFromRow(row)
            guard let parentId = tunnel.targetDrawerId else { break }
            ancestors.append(parentId)
            current = parentId
        }
        ancestors.reverse()
        return ancestors
    }
}
