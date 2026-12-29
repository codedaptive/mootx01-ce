// ManifestRows.swift — LocusKit
//
// Row access to the estate manifest (`manifest`, the key-value table LocusKit
// owns) over a bare PersistenceKit `Storage`, for a host that works on an
// estate file without opening it as an `Estate`: `mootx01 upgrade` opens the
// database storage alone, inside the resident daemon's pause, and a
// `DrawerStore` open would also populate the manifest defaults.
//
// Two operations: read the rows whose key a predicate accepts, and remove a
// list of keys in one transaction. Values round-trip verbatim. A storage
// without LocusKit's schema (no `manifest` table) reads empty and removes
// nothing: the guard reads LocusKit's schema-version ledger
// (`currentSchemaVersion(for:)`), not the table. Per PersistenceKit's contract
// for that call, an absent ledger reads 0 (LocusKit's schema not applied), and
// any other failure of the version call is thrown and rethrown here, never read
// as 0. The manifest row reads and writes rethrow their errors too; none is
// taken for absence. Nothing here knows which keys mean
// what; the caller names them (GeniusLocusKit's manifest preference fold is
// the one caller).
//
// Precondition: the caller has opened LocusKit's declaration on `storage`
// before calling, through `open(schema:)`, or
// `openExisting(schema: LocusKitSchema.schema)` to attach to an estate already
// at the current version. A row read or write on a table not declared on that
// storage instance is refused, so a call on a storage whose ledger holds
// LocusKit but whose instance never opened its declaration fails with the
// refusal rather than reading empty.

import Foundation
import PersistenceKit

/// Manifest rows over a bare storage.
public enum ManifestRows {
    /// The manifest table's name.
    public static let tableName = "manifest"

    /// Whether `storage` holds LocusKit's schema, and so the manifest table.
    public static func exists(in storage: any Storage) async throws -> Bool {
        try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) > 0
    }

    /// Every manifest row whose key `matching` accepts, by key; empty when the
    /// storage holds no manifest. A row whose key or value is not text is
    /// skipped (the manifest stores text only).
    ///
    /// - Precondition: LocusKit's declaration is open on `storage`
    ///   (`open(schema:)`, or `openExisting(schema: LocusKitSchema.schema)`);
    ///   otherwise a storage whose ledger holds LocusKit fails the row read
    ///   with the refusal (see the file header).
    /// - Throws: the storage error.
    public static func values(in storage: any Storage,
                              matching: (String) -> Bool) async throws -> [String: String] {
        guard try await exists(in: storage) else { return [:] }
        let rows = try await storage.rowStore.query(table: tableName, where: nil,
                                                    orderBy: [], limit: nil, offset: nil)
        var values: [String: String] = [:]
        for row in rows {
            if case let .text(key)? = row["key"], matching(key), case let .text(value)? = row["value"] {
                values[key] = value
            }
        }
        return values
    }

    /// Remove `keys` from the manifest in one transaction. A key the manifest
    /// does not hold, or a storage with no manifest, is a no-op. A typed
    /// `ManifestKey` (estate identity and format) is never removed.
    ///
    /// - Precondition: LocusKit's declaration is open on `storage`
    ///   (`open(schema:)`, or `openExisting(schema: LocusKitSchema.schema)`);
    ///   otherwise a storage whose ledger holds LocusKit fails the row write
    ///   with the refusal (see the file header).
    /// - Throws: `LocusKitError.invalidContent` for a `ManifestKey` (nothing
    ///   removed); the storage error (nothing removed).
    public static func remove(_ keys: [String], from storage: any Storage) async throws {
        if let typed = keys.first(where: { ManifestKey(rawValue: $0) != nil }) {
            throw LocusKitError.invalidContent("manifest key '\(typed)' is estate identity and is never removed")
        }
        guard !keys.isEmpty, try await exists(in: storage) else { return }
        try await storage.transaction(isolation: .serializable) { transaction in
            for key in keys {
                _ = try await transaction.rowStore.delete(table: tableName,
                    where: .eq(Column(table: tableName, name: "key"), .text(key)))
            }
        }
    }
}
