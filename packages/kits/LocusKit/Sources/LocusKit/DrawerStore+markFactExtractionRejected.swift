// DrawerStore+markFactExtractionRejected.swift
//
// `markFactExtractionRejected`: Settle one source as REJECTED by the active recipe: sets bits 28
// and 29 together, only while the drawer is live, its content still equals the inference snapshot,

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
    /// Settle one source as REJECTED by the active recipe: sets bits 28 and 29
    /// together, only while the drawer is live, its content still equals the
    /// inference snapshot, and `recipeID` is the active recipe. Returns nil when
    /// the source or recipe changed, 0 when already settled, 1 when written.
    /// The rejected row stays in the estate as the analysis corpus; the reason
    /// lives in the duty's checkpoint row. The caller's `now` stamps the
    /// source transaction's derived rows.
    public func markFactExtractionRejected(
        sourceID: String, expectedContent: String, recipeID: String, now: Date
    ) async throws -> Int? {
        try Self.validateNonEmpty(sourceID, label: "sourceID")
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let selected = try await LocusID.preferredRow(table: "drawers", id: sourceID,
                rows: txn.rowStore, columns: ["id"]) else { return nil }
            let predicate: StoragePredicate = .and([
                .eq(Column(table: "drawers", name: "id"), .text(Self.string(selected["id"]))), // id-binding: stored-row key
                .eq(Column(table: "drawers", name: "content"), .text(expectedContent)),
                Self.factExtractionSourcePredicate,
            ])
            guard let source = try await txn.rowStore.query(table: "drawers",
                where: predicate, orderBy: [], limit: 1, offset: nil,
                columns: ["operationalBitmap"]).first else { return nil }
            let registry = try await txn.rowStore.query(table: "fact_extractor_models", where: .and([
                .eq(Column(table: "fact_extractor_models", name: "recipe_id"), .text(recipeID)),
                .bitmaskAll(Column(table: "fact_extractor_models", name: "is_active"),
                            mask: FactExtractorModelRow.activeFlag),
            ]), orderBy: [], limit: 1, offset: nil)
            guard !registry.isEmpty else { return nil }
            let current = Self.int64(source["operationalBitmap"])
            let settled = DrawerFeatureFlags.factsExtracted.rawValue | DrawerFeatureFlags.factsRejected.rawValue
            if current & DrawerFeatureFlags.factsExtracted.rawValue != 0 { return 0 }
            return try await txn.rowStore.update(
                table: "drawers", values: ["operationalBitmap": .bitmap(current | settled)],
                where: predicate)
        }
    }
}
