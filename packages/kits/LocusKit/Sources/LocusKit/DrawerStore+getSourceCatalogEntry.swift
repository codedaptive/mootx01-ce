// DrawerStore+getSourceCatalogEntry.swift
//
// `getSourceCatalogEntry`: Fetch a source catalog entry by id.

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
    /// Fetch a source catalog entry by id. Returns nil for an absent id — a
    /// routine query miss, not an error, mirroring `getLearnedReference`.
    public func getSourceCatalogEntry(id: String) async throws -> SourceCatalogEntry? {
        let rows = try await storage.rowStore.query(
            table: "source_catalog",
            where: .eq(Column(table: "source_catalog", name: "id"), .text(id))
        )
        return try rows.first.map(Self.sourceCatalogFromRow)
    }
}
