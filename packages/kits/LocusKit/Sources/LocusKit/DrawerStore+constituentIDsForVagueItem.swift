// DrawerStore+constituentIDsForVagueItem.swift
//
// `constituentIDsForVagueItem`: Return the IDs of all constituent drawers for a vague item, by
// reading active `_consolidated_from` tunnels where `sourceDrawerId == vagueDrawerID`.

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
    /// Return the IDs of all constituent drawers for a vague item, by reading
    /// active `_consolidated_from` tunnels where `sourceDrawerId == vagueDrawerID`.
    ///
    /// Used by the two-hop `vagueRecall` verb (hop-2 constituent hydration)
    /// and by the deletion cascade in `expungeGated` for vague items.
    public func constituentIDsForVagueItem(vagueDrawerID: String) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "tunnels",
            where: .and([
                .idEq(Column(table: "tunnels", name: "sourceDrawerId"), vagueDrawerID),
                .eq(Column(table: "tunnels", name: "label"), .text("_consolidated_from")),
                .isNull(Column(table: "tunnels", name: "tombstonedAt"))
            ]),
            orderBy: [],
            limit: nil, offset: nil
        )
        return rows.filter { LocusID.key(Self.string($0["sourceDrawerId"])).utf8.elementsEqual(LocusID.key(vagueDrawerID).utf8) }.compactMap { Self.optString($0["targetDrawerId"]) }
    }
}
