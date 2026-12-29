// DrawerStore+Lineage.swift
//
// Lineage reads: the head order, the active predecessor and the chain through a chosen row store.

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
    /// The total order for lineage heads and siblings, shared by capture and
    /// the revive guard so all backends select the same newest head (B-2).
    static var lineageHeadOrder: [OrderClause] {
        [OrderClause(column: Column(table: "drawers", name: "filedAt"), direction: .descending),
         OrderClause(column: Column(table: "drawers", name: "id"), direction: .descending)]
    }

    /// Find an implicit live predecessor (state < 3: active, pending or
    /// contested; accepted is skipped), ordered by filedAt DESC then id DESC,
    /// limit one. Active and contested supersede;
    /// pending refuses the capture without source writes. Matches the
    /// lineageID, excluding the row being inserted. Uses the
    /// generated state-cluster column so the filter is an indexed
    /// equality range rather than an inline bit expression.
    ///
    /// `rows` defaults to the shared store; capture paths pass their open
    /// transaction's rows so selection and mutation share one source snapshot,
    /// including earlier writes of a batch.
    func findActivePredecessor(
        lineageID: UUID, excludingID: String, in rows: (any RowStore)? = nil
    ) async throws -> String? {
        let rows = try await (rows ?? storage.rowStore).query(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "lineageID"), lineageID),
                // The excluded row in every spelling: the lineage match is
                // spelling-tolerant, so its own twin must not answer.
                .not(.idEq(Column(table: "drawers", name: "id"), excludingID)),
                .lt(Column(table: "drawers", name: "g_state_cluster"), .int(3))
            ]),
            orderBy: Self.lineageHeadOrder,
            limit: 1,
            offset: nil
        )
        return rows.first.map { Self.string($0["id"]) }
    }

    /// `lineageChain(for:)` through a chosen row store: the shared store, or
    /// an open transaction's own rows (`expungeGated` reads the chain inside
    /// its transaction, LOCUSKIT_SPEC § 5 B-8b). Static, so a transaction body can
    /// call it.
    static func lineageChain(for drawerId: String, in rowStore: any RowStore) async throws -> [String] {
        // Step 1: look up the drawer's lineageID.
        let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: rowStore, columns: ["lineageID"])
        guard let row,
              case .text(let rawLineage) = row["lineageID"],
              !rawLineage.isEmpty else {
            return []
        }
        // Step 2: query all drawers sharing this lineageID.
        let chain = try await rowStore.query(
            table: "drawers",
            where: .idEq(Column(table: "drawers", name: "lineageID"), rawLineage),
            orderBy: [], limit: nil, offset: nil,
            columns: ["id"]
        )
        return chain.map { Self.string($0["id"]) }
    }
}
