// DrawerStore+UpdateDatasetContent.swift
//
// Dataset content update (MX-TAB-5).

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
    /// Overwrite the `content` column of a dataset handle drawer with a new
    /// JSON string.
    ///
    /// Used exclusively by `Estate.patchDatasetHandleSignatures` to persist
    /// MX-TAB-5 table and column signatures into the stored
    /// `DatasetHandleContent` JSON without re-running `captureDatasetHandle`.
    ///
    /// The update is a direct column write — no audit event is appended and
    /// no supersession cascade fires. Signature computation is a deterministic
    /// annotation of existing data, not a belief-state change. Writing the
    /// same content twice produces the same JSON (DatasetHandleContent is
    /// deterministic), so the operation is idempotent.
    ///
    /// - Parameters:
    ///   - drawerId: The drawer row id (`Drawer.id`) of the dataset handle.
    ///   - content: The new JSON-encoded `DatasetHandleContent` string.
    ///   - now: The caller's instant for the source transaction's derived rows.
    /// - Returns: Count of rows updated (0 = drawer not found; 1 = success).
    internal func updateDatasetContent(
        drawerId: String,
        content: String,
        now: Date
    ) async throws -> Int {
        // Content changed in place → the content-derived columns
        // (ssc_facts, subject trio) describe the OLD content. NULL-on-edit
        // in the same statement is the regeneration trigger — no staleness
        // flag, no Bool.
        //
        // Wrapped in a serializable transaction to read the current
        // operationalBitmap before writing, so the content-derived bits
        // can be cleared in the same statement as
        // the four distillation columns (§4 invariant: bit and columns
        // travel together). Pre-read cost is acceptable — dataset-content
        // writes are rare (signature computation only).
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let row = try await LocusID.preferredRow(table: "drawers", id: drawerId,
                rows: txn.rowStore, columns: ["operationalBitmap"]) else { return 0 }
            let currentOp = Self.int64(row["operationalBitmap"])
            // Content changed: clear the content-derived bits
            // so the span rows are re-encoded, in the same UPDATE
            // that NULLs the content-derived columns below.
            let clearedOp = currentOp & ~DrawerFeatureFlags.clearedOnContentWrite
            return try await txn.rowStore.update(
                table: "drawers",
                values: Self.withClearedRepresentation([
                    "content": .text(content),
                    "operationalBitmap": .bitmap(clearedOp),
                ]),
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
        }
    }
}
