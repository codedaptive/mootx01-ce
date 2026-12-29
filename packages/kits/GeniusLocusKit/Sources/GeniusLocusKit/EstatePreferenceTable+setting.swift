// EstatePreferenceTable+setting.swift — GeniusLocusKit
//
// The estate settings' reads and writes (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - Estate settings

public extension EstatePreferenceTable {
    /// One setting's value, nil when unset, when the table is absent, or when
    /// `key` is not an estate setting (the read is guarded as the write is, so
    /// it never returns a Jev, closed or level row).
    func setting(_ key: String) async throws -> String? {
        guard EstateSettingKeys.contains(key), try await exists() else { return nil }
        let rows = try await storage.rowStore.query(table: Self.tableName,
            where: .eq(Column(table: Self.tableName, name: "key"), .text(key)))
        guard case .text(let value)? = rows.first?.values["value"] else { return nil }
        return value
    }

    /// Whether the table holds a row under `key`, whatever its value decodes to
    /// (a row sealed under another key ID, or one this posture cannot open,
    /// still counts). The upgrade fold and the seed capsules keep such a row rather than writing
    /// over it.
    func holdsRow(_ key: String) async throws -> Bool {
        guard try await exists() else { return false }
        let rows = try await storage.rowStore.query(table: Self.tableName,
            where: .eq(Column(table: Self.tableName, name: "key"), .text(key)))
        return !rows.isEmpty
    }

    /// Every setting row of the family `prefix`, by key; empty when the table
    /// is absent or when `prefix` is not one of `EstateSettingKeys.prefixes`
    /// (so no other row family can be listed through it).
    func settings(prefix: String) async throws -> [String: String] {
        guard EstateSettingKeys.prefixes.contains(prefix), try await exists() else { return [:] }
        var out: [String: String] = [:]
        for row in try await storage.rowStore.query(table: Self.tableName, where: nil) {
            guard case .text(let key)? = row.values["key"], EstateSettingKeys.contains(key),
                  key.utf8.starts(with: prefix.utf8),
                  case .text(let value)? = row.values["value"] else { continue }
            out[key] = value
        }
        return out
    }

    /// Set the setting `key` to `value`, creating the table when absent. `now`
    /// stamps `updated_at`. A storage primitive: it checks the key, not the
    /// value, and bumps no recall generation. The product writers are the GLK
    /// verbs (`provisionPreference`, `provisionFactConfidenceFloor`,
    /// `provisionModesConfig`, `setDeviceExecutionPreference`). The feature
    /// preference rows go through `GeniusLocusKit.storeFeaturePreference` and
    /// the upgrade fold through `write`, neither through this.
    ///
    /// - Throws: `EstateSettingError.notASetting` for a key outside
    ///   `EstateSettingKeys`, `EstateSettingError.writtenOnlyBySetter` for
    ///   `feature_preference.fact-extraction` (nothing written); the storage error.
    func setSetting(_ key: String, to value: String, now: Date) async throws {
        try await setSettings([(key, value)], now: now)
    }

    /// Set several settings in one transaction, creating the table when absent.
    ///
    /// - Throws: `EstateSettingError.notASetting` for the first key outside
    ///   `EstateSettingKeys`, then `EstateSettingError.writtenOnlyBySetter`
    ///   for `feature_preference.fact-extraction`, whose `enabled` only
    ///   `setFactExtractionEnabled` changes (nothing written); the storage error.
    func setSettings(_ rows: [(String, String)], now: Date) async throws {
        if let refused = rows.first(where: { !EstateSettingKeys.contains($0.0) }) {
            throw EstateSettingError.notASetting(refused.0)
        }
        let setterKey = EstateSettingKeys.featurePreferencePrefix + FactDerivationAdapter.taskID
        if rows.contains(where: { $0.0 == setterKey }) {
            throw EstateSettingError.writtenOnlyBySetter(setterKey)
        }
        try await write(rows, now: now)
    }
}
