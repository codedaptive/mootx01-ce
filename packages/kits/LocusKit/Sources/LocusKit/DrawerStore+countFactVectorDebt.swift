// DrawerStore+countFactVectorDebt.swift
//
// `countFactVectorDebt`: Count of active kg-facts whose bit 14 is clear: the `facts.vectors` drain
// lane's `pending`.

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
    /// Count of active kg-facts whose bit 14 is clear: the `facts.vectors`
    /// drain lane's `pending`. A single `COUNT(*)`, like `countSpanIndexDebt`.
    /// The index's own WHERE is written as a literal (`.literal`), and the
    /// membership test reads `g_state_cluster`, the first column of
    /// `idx_kg_facts_vector_debt_count`, so the count still reads that index
    /// alone.
    public func countFactVectorDebt() async throws -> Int {
        try await storage.rowStore.count(
            table: "kg_facts",
            where: .and([.literal(Self.factVectorDebtPredicate), Self.activeFactPredicate]))
    }
}
