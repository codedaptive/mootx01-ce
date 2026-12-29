// DrawerStore+countDrawerRows.swift
//
// `countDrawerRows`: Count all rows in the `drawers` table using a SQL `COUNT(*)` query.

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
    /// Count all rows in the `drawers` table using a SQL `COUNT(*)` query.
    ///
    /// Unlike `allDrawers(hydrationLevel:limit:)` this bypasses all row-decode
    /// logic, so corrupt rows (e.g. a poison timestamp) are still counted.
    /// This is intentional: the count is used as a "is the estate genuinely
    /// empty or is recall returning zero due to corruption?" sentinel in the
    /// vault-export fail-loud path. A non-zero count when recall returns 0
    /// means at least some rows are corrupt — the export should fail loud
    /// rather than report a successful 0-note export.
    public func countDrawerRows() async throws -> Int {
        try await storage.rowStore.count(table: "drawers", where: nil)
    }
}
