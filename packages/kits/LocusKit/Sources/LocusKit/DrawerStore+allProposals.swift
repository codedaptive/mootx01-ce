// DrawerStore+allProposals.swift
//
// `allProposals`: All proposals estate-wide, ordered by `filedAt` ascending.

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
    /// All proposals estate-wide, ordered by `filedAt` ascending.
    ///
    /// The MCP recall surface calls this to list every proposal without
    /// a target-row filter.
    public func allProposals() async throws -> [Proposal] {
        let rows = try await storage.rowStore.query(
            table: "proposals",
            where: nil,
            orderBy: [OrderClause(column: Column(table: "proposals", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.proposalFromRow)
    }
}
