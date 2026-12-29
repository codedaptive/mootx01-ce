// DrawerStore+addSourceCatalogEntry.swift
//
// `addSourceCatalogEntry`: Insert a source catalog entry.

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
    private static func sourceCatalogValues(_ e: SourceCatalogEntry) -> [String: TypedValue] {
        [
            "id": .text(e.id),
            "kind": .int(Int64(e.kind.rawValue)),
            "handle": .text(e.handle),
            "addedBy": .text(e.addedBy),
            "firstSeen": .timestamp(e.firstSeen),
            "udcCode": .text(e.latticeAnchor.udcCode),
            "udcFacets": e.latticeAnchor.udcFacets.map { TypedValue.text($0) } ?? .null,
            "wikidataQID": e.latticeAnchor.wikidataQID.map { TypedValue.text($0) } ?? .null,
            "wikidataQidsSecondary": e.latticeAnchor.wikidataQidsSecondary.map { TypedValue.text($0) } ?? .null
        ]
    }

    /// Insert a source catalog entry. `handle` and `addedBy` are required,
    /// and the lattice anchor is required per cookbook §2.7 (I-16): an empty
    /// `udcCode` is rejected with `LocusKitError.invalidContent` before the
    /// insert, mirroring `addLearnedReference`. The genuine anchor recorded
    /// here is what the `learn` verb copies onto each `LearnedReference`, so
    /// an empty anchor here would propagate a fabricated identity — hence the
    /// hard rejection. Conflicting ids surface as duplicateKey.
    public func addSourceCatalogEntry(_ e: SourceCatalogEntry) async throws {
        try Self.validateNonEmpty(e.handle, label: "handle")
        try Self.validateNonEmpty(e.addedBy, label: "addedBy")
        try Self.validateNonEmpty(e.latticeAnchor.udcCode, label: "latticeAnchor.udcCode")
        _ = try await storage.rowStore.insert(
            table: "source_catalog", values: Self.sourceCatalogValues(e))
    }
}
