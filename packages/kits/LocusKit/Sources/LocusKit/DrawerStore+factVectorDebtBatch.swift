// DrawerStore+factVectorDebtBatch.swift
//
// `factVectorDebtBatch`: The span-encode duty's fact work items: ACTIVE kg-facts (a declared
// RowState Cluster A raw, `DeclaredStateRaws.currentlyBelieved`) whose bit 14 is clear, ordered by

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
    /// The span-encode duty's fact work items: ACTIVE kg-facts (a declared
    /// RowState Cluster A raw, `DeclaredStateRaws.currentlyBelieved`) whose
    /// bit 14 is clear, ordered by id ascending, at most `limit`, resuming
    /// after `afterFactID` when paging. Bit 14 is never set on insert and is
    /// cleared on every active fact by encoder activation, so this predicate
    /// is the whole fact re-encode policy. `factVectorDebtPredicate` is the
    /// index's WHERE and also admits undeclared raws 4-15, so the read ANDs
    /// `activeFactPredicate` to keep them out.
    public func factVectorDebtBatch(limit: Int, afterFactID: String? = nil) async throws -> [KGFact] {
        var clauses: [StoragePredicate] = [Self.factVectorDebtPredicate, Self.activeFactPredicate]
        if let afterFactID {
            clauses.append(.gt(Column(table: "kg_facts", name: "id"), .text(afterFactID)))
        }
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .and(clauses),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: limit, offset: nil
        )
        return try rows.map(Self.kgFactFromRow)
    }
}
