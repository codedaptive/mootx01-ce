// DrawerStore+allKGFacts.swift
//
// `allKGFacts`: All kg-facts estate-wide in the RowState Cluster-A (active) set — the declared
// raws 0-3 (`DeclaredStateRaws.currentlyBelieved`) — ordered by `filedAt` ascending.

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
    /// All kg-facts estate-wide in the RowState Cluster-A (active) set — the
    /// declared raws 0-3 (`DeclaredStateRaws.currentlyBelieved`) — ordered by
    /// `filedAt` ascending. Keeps active/pending/contested/accepted; drops every
    /// other raw, the retired B/C states and the undeclared raws alike.
    ///
    /// Mirrors `kgFacts(forDrawerID:)` but without the source-drawer predicate.
    ///
    /// Telemetry: emits `locuskit.kgfact.query_result_count`
    /// (tag: query="all") when monitoring is enabled.
    public func allKGFacts() async throws -> [KGFact] {
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: DeclaredStateRaws.membership(Column(table: "kg_facts", name: "g_state_cluster"),
                                                DeclaredStateRaws.currentlyBelieved),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        let result = try await filterAcceptedFactDerivations(rows.map(Self.kgFactFromRow))
        // query="all" labels the estate-wide KGFact query path.
        emitKGFactQuery(
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "all"
        )
        return result
    }
}
