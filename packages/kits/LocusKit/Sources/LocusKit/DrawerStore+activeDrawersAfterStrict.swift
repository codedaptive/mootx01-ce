// DrawerStore+activeDrawersAfterStrict.swift
//
// `activeDrawersAfterStrict`: Bounded active-drawer page for maintenance operations that must not
// skip a corrupt row and then mistake a short decoded page for EOF.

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
    /// Bounded active-drawer page for maintenance operations that must not
    /// skip a corrupt row and then mistake a short decoded page for EOF.
    /// Unlike the recall-facing resilient scan of `activeDrawersAfter`, any malformed drawer
    /// fails the maintenance operation before its cursor advances.
    public func activeDrawersAfterStrict(id afterID: String?, limit: Int) async throws -> [Drawer] {
        let idColumn = Column(table: "drawers", name: "id")
        let tombstoneClause = StoragePredicate.isNull(Column(table: "drawers", name: "tombstonedAt"))
        let predicate: StoragePredicate = afterID.map {
            .and([tombstoneClause, .gt(idColumn, .text($0))])
        } ?? tombstoneClause
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: predicate,
            orderBy: [OrderClause(column: idColumn, direction: .ascending)],
            limit: limit,
            offset: nil
        )
        return try decodeDrawerRows(rows)
    }
}
