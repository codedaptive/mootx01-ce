// DrawerStore+countKGFactRows.swift
//
// `countKGFactRows`: Count all rows in the `kg_facts` table using a SQL `COUNT(*)` query.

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
    /// Count all rows in the `kg_facts` table using a SQL `COUNT(*)` query.
    ///
    /// Returns the total row count including retired facts.
    /// Unlike `allKGFacts().count`, no row is decoded and no row data is loaded.
    ///
    /// Used by the composite topology-change signature
    /// (`GeniusLocusKit.topologyChangeSignature(for:)`) so the autonomic governor
    /// detects standalone KG-fact writes, which produce no audit event, between cadences.
    ///
    /// One `SELECT COUNT(*) FROM kg_facts` through the row store.
    public func countKGFactRows() async throws -> Int {
        try await storage.rowStore.count(table: "kg_facts", where: nil)
    }
}
