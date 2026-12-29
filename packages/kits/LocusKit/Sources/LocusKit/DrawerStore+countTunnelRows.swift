// DrawerStore+countTunnelRows.swift
//
// `countTunnelRows`: Count all rows in the `tunnels` table using a SQL `COUNT(*)` query.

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
    /// Count all rows in the `tunnels` table using a SQL `COUNT(*)` query.
    ///
    /// Returns the total row count including tombstoned tunnels.
    /// Unlike `allTunnels().count`, no row is decoded and no row data is loaded.
    ///
    /// One `SELECT COUNT(*) FROM tunnels` through the row store.
    public func countTunnelRows() async throws -> Int {
        try await storage.rowStore.count(table: "tunnels", where: nil)
    }
}
