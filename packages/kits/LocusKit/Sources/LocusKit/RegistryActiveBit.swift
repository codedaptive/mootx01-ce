// RegistryActiveBit.swift
//
// Bit 0 of a model registry's `is_active` bitmap marks the active row
// (`encoder_models`, `fact_extractor_models`). The other bits are reserved,
// so every write here changes bit 0 alone: a projected read of the carriers, then
// one UPDATE per row with the literal new value, because PersistenceKit's
// RowStore has no bitwise UPDATE expression.

import PersistenceKit

/// Demotes and promotes registry rows by bit 0 of `is_active`, keeping the
/// row's other bits.
enum RegistryActiveBit {

    /// Clears `flag` on every row of `table` that carries it.
    static func demote(table: String, key: String, flag: Int64, in rowStore: any RowStore) async throws {
        let carriers = try await rowStore.query(
            table: table,
            where: .bitmaskAll(Column(table: table, name: "is_active"), mask: flag),
            orderBy: [], limit: nil, offset: nil, columns: [key, "is_active"])
        for row in carriers {
            guard case let .text(id) = row[key] ?? .null else { continue }
            _ = try await rowStore.update(
                table: table, values: ["is_active": .int(storedBitmapValue(row["is_active"]) & ~flag)],
                where: .eq(Column(table: table, name: key), .text(id)))
        }
    }

    /// Makes the row whose `key` is `id` the one row carrying `flag`: clears
    /// it everywhere, then sets it on that row.
    ///
    /// - Throws: `LocusKitError.invalidContent` when no row has `id`.
    static func activate(table: String, key: String, id: String, flag: Int64,
                         in rowStore: any RowStore) async throws {
        let match: StoragePredicate = .eq(Column(table: table, name: key), .text(id))
        guard let target = try await rowStore.query(
            table: table, where: match, orderBy: [], limit: 1, offset: nil,
            columns: [key, "is_active"]).first else {
            throw LocusKitError.invalidContent("\(table) has no row for \(key) \(id)")
        }
        try await demote(table: table, key: key, flag: flag, in: rowStore)
        // Bit 0 is set below whatever the read held, so the demote above
        // cannot make this value stale.
        _ = try await rowStore.update(
            table: table, values: ["is_active": .int(storedBitmapValue(target["is_active"]) | flag)], where: match)
    }
}
