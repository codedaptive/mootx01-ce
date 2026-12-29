// DrawerStore+setSpanIndexed.swift
//
// `setSpanIndexed`: Set bit 27 (`spanIndexed`) on one drawer after its span rows were written
// under the active encoder model.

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
    /// Set bit 27 (`spanIndexed`) on one drawer after its span rows were
    /// written under the active encoder model. A DERIVED SIGNAL write (the
    /// duty owns it): no audit event, no cascade, no digest bump.
    /// Read-modify-write in one serializable transaction, the same shape as
    /// `setAnomalousFlag`, so a concurrent content write cannot interleave
    /// between the read and the write. The caller's `now` stamps the source
    /// transaction's derived rows.
    ///
    /// - Returns: Count of rows updated (0 = drawer not found or bit already
    ///   set; 1 = success).
    @discardableResult
    public func setSpanIndexed(drawerId: String, now: Date) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore, columns: ["operationalBitmap"])
            guard let row else { return 0 }
            let currentOp = Self.int64(row["operationalBitmap"])
            let updatedOp = currentOp | DrawerFeatureFlags.spanIndexed.rawValue
            guard updatedOp != currentOp else { return 0 }
            return try await txn.rowStore.update(
                table: "drawers",
                values: ["operationalBitmap": .bitmap(updatedOp)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
        }
    }
}
