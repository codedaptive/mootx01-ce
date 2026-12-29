// DrawerStore+markFactExtractionSettled.swift
//
// `markFactExtractionSettled`: Settle one source for the active recipe from a peer result this
// device accepted: sets bit 28 alone, only while the drawer is a live extraction source, its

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
    /// Settle one source for the active recipe from a peer result this device
    /// accepted: sets bit 28 alone, only while the drawer is a live extraction
    /// source, its content still equals `expectedContent`, and `recipeID` is the
    /// active recipe, all in one serializable source transaction (the guard
    /// `markFactExtractionRejected` uses, so a recipe activation landing first
    /// leaves the source owed). Returns nil when the source or recipe changed,
    /// 0 when already settled, 1 when written. The caller's `now` stamps the
    /// source transaction's derived rows.
    public func markFactExtractionSettled(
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
            if current & DrawerFeatureFlags.factsExtracted.rawValue != 0 { return 0 }
            // Bit 28 alone: the accepted result is a settlement, not a rejection.
            return try await txn.rowStore.update(
                table: "drawers",
                values: ["operationalBitmap": .bitmap(current | DrawerFeatureFlags.factsExtracted.rawValue)],
                where: predicate)
        }
    }
}
