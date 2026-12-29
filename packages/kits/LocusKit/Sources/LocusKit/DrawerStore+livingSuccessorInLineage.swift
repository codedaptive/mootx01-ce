// DrawerStore+livingSuccessorInLineage.swift
//
// `livingSuccessorInLineage`: Find a living successor sharing `lineageID`, excluding
// `excludingID`.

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
    /// Find a living successor sharing `lineageID`, excluding `excludingID`.
    ///
    /// A "living successor" is any row in the same content lineage that
    /// currently occupies a Cluster-A state — active, pending, contested,
    /// or accepted (a declared raw 0-3, `DeclaredStateRaws.currentlyBelieved`,
    /// per cookbook §2.3). This is the lineage head: the row that superseded
    /// the excluded predecessor (or a later link in the chain).
    ///
    /// The revive guard (`Estate.mutate` with `.revive`) consults this to
    /// decide whether reviving a superseded row would create two active
    /// rows claiming the same lineage position — a domain contradiction
    /// (cookbook §6.2). The predicate is the declared set 0-3, wider than
    /// `findActivePredecessor`'s `< 3`: a living successor includes the
    /// audit-grade `accepted` state, which implicit predecessor selection
    /// intentionally skips. Named-predecessor capture can supersede accepted.
    ///
    /// - Returns: the living successor's id, selected by filedAt DESC then id
    ///   DESC, limit one (the same total order as implicit capture), or nil.
    public func livingSuccessorInLineage(
        lineageID: UUID, excludingID: String
    ) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "lineageID"), lineageID),
                // The excluded row in every spelling: the lineage match is
                // spelling-tolerant, so its own twin must not answer.
                .not(.idEq(Column(table: "drawers", name: "id"), excludingID)),
                // Living = RowState Cluster A, the declared raws 0-3. An
                // undeclared raw reads as `.rejected`, so it is not living.
                DeclaredStateRaws.membership(Column(table: "drawers", name: "g_state_cluster"),
                                             DeclaredStateRaws.currentlyBelieved)
            ]),
            orderBy: Self.lineageHeadOrder,
            limit: 1,
            offset: nil
        )
        return rows.first.map { Self.string($0["id"]) }
    }
}
