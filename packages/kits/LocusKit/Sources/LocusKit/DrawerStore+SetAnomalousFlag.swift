// DrawerStore+SetAnomalousFlag.swift
//
// `setAnomalousFlag`.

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
    /// Set or clear bit 26 (`isAnomalous`) on one drawer's `operationalBitmap`.
    ///
    /// This is a DERIVED SIGNAL write — it carries no audit event, no
    /// supersession cascade, no lifecycle or lineage field touched, and no
    /// content digest or revision bump. The anomaly flag is computed by
    /// GeniusLocusKit's room-cohesion sweep, not asserted by a user or
    /// belief-state change.
    ///
    /// Implemented as a read-modify-write within a single serializable
    /// transaction, the pattern every bitmap-bit write here follows
    /// (`setSpanIndexed` too): the read and the write are atomic so two
    /// concurrent sweep iterations on the same drawer cannot interleave.
    ///
    /// - Parameters:
    ///   - drawerId: The `Drawer.id` whose bit should change.
    ///   - anomalous: `true` sets bit 26; `false` clears it.
    ///   - now: The caller's instant; it stamps the source transaction (the
    ///     observer's derived rows). The bit itself carries no timestamp.
    /// - Returns: Count of rows updated (0 = drawer not found; 1 = success).
    public func setAnomalousFlag(
        drawerId: String,
        anomalous: Bool,
        now: Date
    ) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore, columns: ["operationalBitmap"])
            guard let row else { return 0 }
            let currentOp = Self.int64(row["operationalBitmap"])
            let updatedOp: Int64
            if anomalous {
                // Set bit 26 — drawer is a low-cohesion outlier.
                updatedOp = currentOp | DrawerFeatureFlags.isAnomalous.rawValue
            } else {
                // Clear bit 26 — drawer is not anomalous (or room too small).
                updatedOp = currentOp & ~DrawerFeatureFlags.isAnomalous.rawValue
            }
            // Skip the write if the bitmap is unchanged — avoids spurious
            // UPDATE traffic when the sweep re-runs on a stable estate.
            guard updatedOp != currentOp else { return 0 }
            return try await txn.rowStore.update(
                table: "drawers",
                values: ["operationalBitmap": .bitmap(updatedOp)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
        }
    }
}
