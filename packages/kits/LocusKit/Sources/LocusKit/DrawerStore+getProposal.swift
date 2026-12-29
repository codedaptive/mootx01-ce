// DrawerStore+getProposal.swift
//
// `getProposal`: Fetch a Proposal by id.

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
    /// Fetch a Proposal by id. Returns nil for an absent id — a routine
    /// query miss, not an error, mirroring `getKGFact` / `getDrawer`.
    public func getProposal(id: String) async throws -> Proposal? {
        let rows = try await storage.rowStore.query(
            table: "proposals",
            where: .eq(Column(table: "proposals", name: "id"), .text(id))
        )
        return try rows.first.map(Self.proposalFromRow)
    }
}
