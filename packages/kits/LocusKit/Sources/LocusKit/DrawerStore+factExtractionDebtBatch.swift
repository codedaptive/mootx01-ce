// DrawerStore+factExtractionDebtBatch.swift
//
// `factExtractionDebtBatch`: Active or superseded, non-empty sources whose extraction bit is
// clear.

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
    /// Active or superseded, non-empty sources whose extraction bit is clear.
    public func factExtractionDebtBatch(
        limit: Int, afterDrawerID: String? = nil
    ) async throws -> [Drawer] {
        var clauses = [Self.factExtractionDebtPredicate]
        if let afterDrawerID {
            clauses.append(.gt(Column(table: "drawers", name: "id"), .text(afterDrawerID)))
        }
        let rows = try await storage.rowStore.query(
            table: "drawers", where: .and(clauses),
            orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
            limit: limit, offset: nil, columns: nil)
        return try Self.decodeDrawerRowsSkipCorrupt(rows, scan: "factExtractionDebtBatch")
    }
}
