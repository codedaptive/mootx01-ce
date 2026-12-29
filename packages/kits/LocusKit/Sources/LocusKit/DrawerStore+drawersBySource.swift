// DrawerStore+drawersBySource.swift
//
// `drawersBySource`: All non-tombstoned drawers for a source file, ordered by chunkIndex then
// eventTime.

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
    /// All non-tombstoned drawers for a source file, ordered by
    /// chunkIndex then eventTime.
    public func drawersBySource(file: String) async throws -> [Drawer] {
        let (rows, _) = try await storage.rowStore.querySkipCorrupt(
            table: "drawers",
            where: .and([
                .eq(Column(table: "drawers", name: "sourceFile"), .text(file)),
                .isNull(Column(table: "drawers", name: "tombstonedAt"))
            ]),
            orderBy: [
                OrderClause(column: Column(table: "drawers", name: "chunkIndex"), direction: .ascending),
                OrderClause(column: Column(table: "drawers", name: "eventTime"), direction: .ascending)
            ],
            limit: nil, offset: nil, columns: nil
        )
        return try decodeDrawerRowsResilient(rows, scan: "drawersBySource(file:)")
    }
}
