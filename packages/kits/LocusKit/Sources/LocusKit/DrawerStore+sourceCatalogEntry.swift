// DrawerStore+sourceCatalogEntry.swift
//
// `sourceCatalogEntry`: Fetch the source catalog entry whose `handle` matches, if any.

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
    /// Fetch the source catalog entry whose `handle` matches, if any.
    /// Resolves through `idx_source_catalog_handle`. The learn verb's
    /// source-resolution probe: "do we already catalog this source?".
    /// Returns the first match (handles are not unique-constrained; the
    /// learn verb catalogs at most one entry per handle), or nil.
    public func sourceCatalogEntry(forHandle handle: String) async throws -> SourceCatalogEntry? {
        let rows = try await storage.rowStore.query(
            table: "source_catalog",
            where: .eq(Column(table: "source_catalog", name: "handle"), .text(handle)),
            orderBy: [OrderClause(column: Column(table: "source_catalog", name: "firstSeen"), direction: .ascending)],
            limit: 1, offset: nil
        )
        return try rows.first.map(Self.sourceCatalogFromRow)
    }
}
