// DerivationSyncStorage+SourceDrawers.swift
//
// The stored copies of an outbound row's source drawer. The two ports spell a
// UUID id differently (LOCUSKIT_SPEC § ID binding), so a row may name its
// source in one spelling while this device holds the drawer under the other,
// or under both. UUID text is looked up in either case; other text matches as
// given.

import LocusKit
import PersistenceKit

extension DerivationSyncStorage {
    /// Every `drawers` row whose `id` is one of `LocusID.spellings(sourceID)`:
    /// the text as given first, then, for UUID text, its uppercase and
    /// lowercase forms. UUID text is looked up in either case; other text
    /// matches as given. Each stored row appears once, in that order.
    static func sourceDrawers(_ sourceID: String, rows: any RowStore) async throws -> [StorageRow] {
        var drawers: [StorageRow] = []
        for spelling in LocusID.spellings(sourceID) {
            if let drawer = try await rows.query(table: "drawers",
                where: .eq(Column(table: "drawers", name: "id"), .text(spelling)),
                orderBy: [], limit: 1, offset: nil).first {
                drawers.append(drawer)
            }
        }
        return drawers
    }
}
