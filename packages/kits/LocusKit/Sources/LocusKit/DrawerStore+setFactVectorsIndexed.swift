// DrawerStore+setFactVectorsIndexed.swift
//
// `setFactVectorsIndexed`: Set or clear bit 14 (`factVectorsIndexed`) on one kg-fact row: set
// after the fact's two span vectors were written under the active encoder model, cleared after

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
    /// Set or clear bit 14 (`factVectorsIndexed`) on one kg-fact row: set
    /// after the fact's two span vectors were written under the active
    /// encoder model, cleared after they were deleted. A DERIVED SIGNAL write,
    /// the same class as drawer bit 27 (`setSpanIndexed`): no audit event, no
    /// cascade. Read-modify-write in one serializable transaction so a
    /// concurrent gated write (a withdrawal) cannot interleave between the
    /// read and the write.
    ///
    /// - Returns: Count of rows updated (0 = fact not found or the bit already
    ///   had the requested value; 1 = success).
    @discardableResult
    public func setFactVectorsIndexed(factID: String, indexed: Bool) async throws -> Int {
        try Self.validateNonEmpty(factID, label: "factID")
        return try await storage.transaction(isolation: .serializable) { txn in
            let rows = try await txn.rowStore.query(
                table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)),
                orderBy: [], limit: 1, offset: nil, columns: ["operationalBitmap"]
            )
            guard let row = rows.first else { return 0 }
            let current = Self.int64(row["operationalBitmap"])
            let updated = indexed
                ? current | KGFact.factVectorsIndexedFlag
                : current & ~KGFact.factVectorsIndexedFlag
            guard updated != current else { return 0 }
            return try await txn.rowStore.update(
                table: "kg_facts",
                values: ["operationalBitmap": .bitmap(updated)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(factID))
            )
        }
    }
}
