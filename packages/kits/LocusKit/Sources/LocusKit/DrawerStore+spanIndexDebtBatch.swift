// DrawerStore+spanIndexDebtBatch.swift
//
// `spanIndexDebtBatch`: The span-encode duty's work items: active drawers with non-empty content
// whose bit 27 is clear, oldest first, at most `limit`, resuming after `afterDrawerID` when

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
    /// The span-encode duty's work items: active drawers with non-empty
    /// content whose bit 27 is clear, oldest first, at most `limit`, resuming
    /// after `afterDrawerID` when paging. Empty-content active rows
    /// (gate-rejected erasure scrubs) carry nothing to encode and are
    /// excluded. Bit 27 is cleared by every content write and by encoder
    /// activation, so this predicate is the whole re-encode policy. Full
    /// rows are returned because the duty needs `content` and
    /// `content_hash`.
    public func spanIndexDebtBatch(limit: Int, afterDrawerID: String? = nil) async throws -> [Drawer] {
        var clauses: [StoragePredicate] = [Self.spanIndexDebtPredicate]
        if let afterDrawerID {
            clauses.append(.gt(Column(table: "drawers", name: "id"), .text(afterDrawerID)))
        }
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and(clauses),
            orderBy: [
                OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending),
            ],
            limit: limit, offset: nil, columns: nil
        )
        return try Self.decodeDrawerRowsSkipCorrupt(rows, scan: "spanIndexDebtBatch")
    }
}
