// DrawerStore+Proposals.swift
//
// `proposals(forTargetRowID:)`: the proposals targeting a row.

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
    /// All proposals targeting a given row, ordered by `filedAt`
    /// ascending. Resolves through the `idx_proposals_target` index on
    /// `targetRowID`. Mirrors `kgFacts(forDrawerID:)`.
    public func proposals(forTargetRowID targetRowID: String) async throws -> [Proposal] {
        let rows = try await storage.rowStore.query(
            table: "proposals",
            where: .eq(Column(table: "proposals", name: "targetRowID"), .text(targetRowID)),
            orderBy: [OrderClause(column: Column(table: "proposals", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.proposalFromRow)
    }
}
