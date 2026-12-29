// DrawerStore+RetiredFactVectorHolders.swift
//
// `retiredFactVectorHolders`: the ids of retired and undeclared fact vector holders.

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
    /// Ids of RETIRED kg-facts whose bit 14 is still set: every fact outside
    /// the declared Cluster A raws. Every retire here sets the bit, and it
    /// stays set until the rows are deleted under every encoder lane, by the
    /// retire verb or, for a retire that cannot reach SynapseKit (the
    /// extraction publication's replacement retire) or whose delete failed, by
    /// the span-encode duty's sweep, which reads this. Ordered by id ascending,
    /// at most `limit`, resuming after `afterFactID` when paging (the sweep's
    /// cursor, so a holder whose delete keeps failing cannot hold back the ones
    /// behind it).
    ///
    /// Two reads, merged. `retiredFactVectorHolderPredicate` is the index's
    /// WHERE and covers raws at or above `RowState.activeClusterUpperBoundRaw`;
    /// undeclared raws 4-15 sit below that floor and are read by
    /// `undeclaredHolderPredicate`. Each read yields its first `limit` ids past
    /// the cursor, so the first `limit` of their union is the page.
    public func retiredFactVectorHolders(limit: Int, afterFactID: String? = nil) async throws -> [String] {
        let indexed = try await holderIDs(Self.retiredFactVectorHolderPredicate, limit: limit, afterFactID: afterFactID)
        let undeclared = try await holderIDs(Self.undeclaredHolderPredicate, limit: limit, afterFactID: afterFactID)
        // SQLite orders ids by bytes (BINARY collation), so the merge compares UTF-8 bytes too.
        return Array((indexed + undeclared)
            .sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
            .prefix(limit))
    }

    /// The ids of the kg-facts `predicate` admits past `afterFactID`, ascending,
    /// at most `limit`.
    private func holderIDs(_ predicate: StoragePredicate, limit: Int, afterFactID: String?) async throws -> [String] {
        var clauses: [StoragePredicate] = [predicate]
        if let afterFactID {
            clauses.append(.gt(Column(table: "kg_facts", name: "id"), .text(afterFactID)))
        }
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .and(clauses),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "id"), direction: .ascending)],
            limit: limit, offset: nil, columns: ["id"]
        )
        return rows.compactMap {
            guard case let .text(id) = $0["id"] ?? .null else { return nil }
            return id
        }
    }
}
