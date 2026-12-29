// DrawerStore+associationsFrom.swift
//
// `associationsFrom`: All non-tombstoned associations from a source wing/room pair, ordered by
// `filedAt` ascending.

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
    /// All non-tombstoned associations from a source wing/room pair, ordered
    /// by `filedAt` ascending. Resolves through `idx_associations_source`.
    /// Mirrors `tunnelsFrom(wing:room:)`.
    public func associationsFrom(wing: String, room: String) async throws -> [Association] {
        let rows = try await storage.rowStore.query(
            table: "associations",
            where: .and([
                .eq(Column(table: "associations", name: "sourceWing"), .text(wing)),
                .eq(Column(table: "associations", name: "sourceRoom"), .text(room)),
                .isNull(Column(table: "associations", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(column: Column(table: "associations", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        return try rows.map(Self.associationFromRow)
    }
}
