// DrawerStore+addLearnedReference.swift
//
// `addLearnedReference`: Insert a learned reference.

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
    /// Insert a learned reference. `handle` and `addedBy` are required, and
    /// the lattice anchor is required per cookbook §2.7 (I-16): an empty
    /// `udcCode` is rejected with `LocusKitError.invalidContent` before the
    /// insert, mirroring `addAssociation`. Conflicting ids surface as
    /// duplicateKey. (`sourceCatalogID` is intentionally not validated
    /// non-empty — a reference may be learned without a catalog entry.)
    public func addLearnedReference(_ r: LearnedReference) async throws {
        try Self.validateNonEmpty(r.handle, label: "handle")
        try Self.validateNonEmpty(r.addedBy, label: "addedBy")
        try Self.validateNonEmpty(r.latticeAnchor.udcCode, label: "latticeAnchor.udcCode")
        _ = try await storage.rowStore.insert(
            table: "learned_references", values: Self.learnedReferenceValues(r))
    }

    private static func learnedReferenceValues(_ r: LearnedReference) -> [String: TypedValue] {
        [
            "id": .text(r.id),
            "sourceCatalogID": .text(r.sourceCatalogID),
            "handle": .text(r.handle),
            "addedBy": .text(r.addedBy),
            "filedAt": .timestamp(r.filedAt),
            "tombstonedAt": r.tombstonedAt.map { TypedValue.timestamp($0) } ?? .null,
            "removedByBatch": r.removedByBatch.map { TypedValue.text($0) } ?? .null,
            "udcCode": .text(r.latticeAnchor.udcCode),
            "udcFacets": r.latticeAnchor.udcFacets.map { TypedValue.text($0) } ?? .null,
            "wikidataQID": r.latticeAnchor.wikidataQID.map { TypedValue.text($0) } ?? .null,
            "wikidataQidsSecondary": r.latticeAnchor.wikidataQidsSecondary.map { TypedValue.text($0) } ?? .null,
            "adjectiveBitmap": .bitmap(r.adjectiveBitmap),
            "operationalBitmap": .bitmap(r.operationalBitmap),
            "provenanceBitmap": .bitmap(r.provenanceBitmap)
        ]
    }
}
