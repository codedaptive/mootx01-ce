// DrawerStore+SetFactsExtracted.swift
//
// `setFactsExtracted`: setting the facts-extracted bit.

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
    /// Mark distilled fact extraction settled for the current content and
    /// active recipe. Zero accepted facts is still settled work. `now` is the
    /// caller's instant for the source transaction's derived rows.
    @discardableResult
    public func setFactsExtracted(drawerId: String, now: Date) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore, columns: ["operationalBitmap"])
            guard let row else { return 0 }
            let current = Self.int64(row["operationalBitmap"])
            let updated = current | DrawerFeatureFlags.factsExtracted.rawValue
            guard current != updated else { return 0 }
            return try await txn.rowStore.update(
                table: "drawers", values: ["operationalBitmap": .bitmap(updated)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"])))) // id-binding: stored-row key
        }
    }

    /// Compare-and-set form used by the extraction duty. The bit is written
    /// only while the row is live and its content still exactly matches the
    /// snapshot sent to inference, closing the final rewrite race. `now` is
    /// the caller's instant for the source transaction's derived rows.
    @discardableResult
    public func setFactsExtracted(
        drawerId: String, ifContentMatches expectedContent: String, now: Date
    ) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        let id = Column(table: "drawers", name: "id")
        let content = Column(table: "drawers", name: "content")
        let tombstone = Column(table: "drawers", name: "tombstonedAt")
        let op = Column(table: "drawers", name: "operationalBitmap")
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let selected = try await LocusID.preferredRow(table: "drawers", id: drawerId,
                rows: txn.rowStore, columns: ["id"]) else { return 0 }
            let predicate: StoragePredicate = .and([
                .eq(id, .text(Self.string(selected["id"]))), .eq(content, .text(expectedContent)), // id-binding: stored-row key
                .isNull(tombstone),
            ])
            let rows = try await txn.rowStore.query(
                table: "drawers", where: predicate, orderBy: [], limit: 1,
                offset: nil, columns: ["operationalBitmap"])
            guard let row = rows.first else { return 0 }
            let current = Self.int64(row["operationalBitmap"])
            let updated = current | DrawerFeatureFlags.factsExtracted.rawValue
            guard current != updated else { return 1 }
            return try await txn.rowStore.update(
                table: "drawers", values: ["operationalBitmap": .bitmap(updated)],
                where: .and([predicate, .bitmaskNone(
                    op, mask: DrawerFeatureFlags.factsExtracted.rawValue)]))
        }
    }
}
