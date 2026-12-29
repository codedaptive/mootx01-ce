// EstatePreferenceTable.swift — GeniusLocusKit
//
// The estate's declared preferences table: the server preferences held as rows
// in the estate database rather than in the settings `config.json`, plus the
// Jev judge's key and switch.
//
//     estate_preferences(key TEXT PRIMARY KEY, value TEXT, keyID TEXT NULL, updated_at TEXT)
//
// One row per `EstatePreferenceRow`; an absent row is unset. `config.json`
// keeps only what a server needs to boot (device paths, daemon cadence,
// compute placement); see GENIUSLOCUSKIT_SPEC "Estate preferences table".
//
// Protection follows the estate's at-rest mode, never a table switch:
// - full database (SQLCipher, every registered SQLite estate by default):
//   the whole file is ciphertext, so every row is;
// - row encryption (Mode 2): `value` is sealed per row under the estate key
//   (PersistenceKit's protected-columns map lists `estate_preferences.value`;
//   that is why the table declares `keyID`);
// - plaintext (a transient estate, or a registered one whose manifest
//   declares plaintext): rows are in the clear. This is the unencrypted mode
//   benchmarking uses; it is chosen by the estate's posture
//   (`EstateOpenPosture`), so an encrypted estate's table is never plaintext.
//
// The table has its own kit ID (`GeniusLocusKitPreferences`) and is not part
// of the GLK composite schema: adding it needs no schema ladder hop. It is
// created by provision, by `mootx01 upgrade` and by every write; a read of an
// estate that has no table reads every row unset. It is never in a sync
// manifest, so no row leaves the device through federation.
//
// The Jev judge rows, the quality-level family and the estate settings sit in
// EstatePreferenceTable+setJevJudge.swift, EstatePreferenceTable+qualityLevel.swift and
// EstatePreferenceTable+setting.swift, with their keys and errors in their own files.

import Foundation
import PersistenceKit
import SubstrateTypes

/// The estate preferences table over one estate's storage.
public struct EstatePreferenceTable: Sendable {
    /// The table name.
    public static let tableName = "estate_preferences"
    /// The kit ID recorded in PersistenceKit's migrations table.
    public static let kitID = "GeniusLocusKitPreferences"
    /// The declaration. `keyID` is nullable: only a row sealed on a Mode 2
    /// estate carries one.
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: kitID, version: 1,
        tables: [TableDeclaration(name: tableName, columns: [
            .text("key"), .text("value"), .text("keyID", nullable: true), .text("updated_at")],
            primaryKey: ["key"])])

    package let storage: any Storage
    /// The estate the table's audit events name (event estate and row id).
    let estateID: UUID

    /// The table over `storage`. `estateID` names the estate in the audit
    /// events of Jev row writes; nil takes the storage configuration's.
    /// `GeniusLocusKit.preferenceTable(for:)` passes the handle's.
    public init(storage: any Storage, estateID: UUID? = nil) {
        self.storage = storage
        self.estateID = estateID ?? storage.configuration.estateID
    }

    /// Create the table when it is absent; a no-op when it exists.
    public func ensure() async throws {
        try await storage.open(schema: Self.schemaDeclaration)
    }

    /// Whether the table exists in this estate. The ledger decides: version 0
    /// is absent. A recorded table has its declaration registered on this
    /// storage with `openExisting` (no DDL, no write) before this returns, so
    /// the read or delete that follows is declared on this instance, a reopened
    /// one included (S-205 item 5). Every reader and `remove` call this first;
    /// writers go through `ensure()`, which opens the declaration itself.
    /// Throws when the recorded table does not validate against the
    /// declaration, or the ledger records a version this build does not declare.
    public func exists() async throws -> Bool {
        guard try await storage.currentSchemaVersion(for: Self.kitID) > 0 else { return false }
        try await storage.openExisting(schema: Self.schemaDeclaration)
        return true
    }

    /// Every set row, by row; empty when the table is absent. A row whose key
    /// names no `EstatePreferenceRow` is skipped: a quality level row
    /// (`qualityLevelRows` reads those) or a later build's row.
    public func values() async throws -> [EstatePreferenceRow: String] {
        guard try await exists() else { return [:] }
        let rows = try await storage.rowStore.query(table: Self.tableName, where: nil)
        var out: [EstatePreferenceRow: String] = [:]
        for row in rows {
            guard case .text(let key)? = row.values["key"], let name = EstatePreferenceRow(rawValue: key),
                  case .text(let value)? = row.values["value"] else { continue }
            out[name] = value
        }
        return out
    }

    /// One row's value, nil when unset.
    public func value(_ row: EstatePreferenceRow) async throws -> String? {
        guard try await exists() else { return nil }
        let rows = try await storage.rowStore.query(table: Self.tableName,
            where: .eq(Column(table: Self.tableName, name: "key"), .text(row.rawValue)))
        guard case .text(let value)? = rows.first?.values["value"] else { return nil }
        return value
    }

    /// Set `row` to `value`, creating the table when absent. `now` stamps
    /// `updated_at` (ISO8601 TEXT, UTC); the caller passes it.
    public func set(_ row: EstatePreferenceRow, to value: String, now: Date) async throws {
        try await set([(row, value)], now: now)
    }

    /// Set several rows in one transaction, creating the table when absent.
    ///
    /// - Throws: `JevJudgeSettingError.jevRowNeedsJevSetter` for a Jev row
    ///   (nothing written): only `setJevJudge` writes those, audited.
    public func set(_ rows: [(EstatePreferenceRow, String)], now: Date) async throws {
        guard rows.allSatisfy({ !EstatePreferenceRow.jevRows.contains($0.0) }) else {
            throw JevJudgeSettingError.jevRowNeedsJevSetter
        }
        try await write(rows.map { ($0.0.rawValue, $0.1) }, now: now)
    }

    /// Whether the storage configuration leaves this table's values unencrypted:
    /// PostgreSQL without row encryption, or any other backend with plaintext or
    /// encryption off. For in-memory storage this still reports the configured mode.
    public var storesInClear: Bool {
        let configuration = storage.configuration
        if case .postgresql = configuration.backend {
            return configuration.encryptionConfig.mode != .rowEncryption
        }
        return [.plaintext, .off].contains(configuration.encryptionConfig.mode)
    }
}
