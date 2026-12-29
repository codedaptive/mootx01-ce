// DrawerStore+LearnedReferences.swift
//
// `learnedReferences(forSourceCatalogID:)`: the references learned from a source catalog entry.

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
    /// All non-tombstoned references learned from a source catalog entry,
    /// ordered by `filedAt` ascending. Resolves through
    /// `idx_learned_references_source`. Mirrors `associationsFrom`; the
    /// refresh-sweep query path for a source's references.
    public func learnedReferences(forSourceCatalogID sourceCatalogID: String) async throws -> [LearnedReference] {
        let rows = try await storage.rowStore.query(
            table: "learned_references",
            where: .and([
                .eq(Column(table: "learned_references", name: "sourceCatalogID"), .text(sourceCatalogID)),
                .isNull(Column(table: "learned_references", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(column: Column(table: "learned_references", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.learnedReferenceFromRow)
    }
}
