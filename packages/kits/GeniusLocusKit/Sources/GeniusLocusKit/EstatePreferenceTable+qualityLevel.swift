// EstatePreferenceTable+qualityLevel.swift — GeniusLocusKit
//
// The fact quality-level rows' read and write (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The per-kind quality levels

public extension EstatePreferenceTable {
    /// Every set quality level row of a known kind, kind → the stored text;
    /// empty when the table is absent. A row naming an unknown kind is
    /// skipped (a later build's kind). The text is returned as stored, so a
    /// reader decides what a value that names no level means.
    func qualityLevelRows() async throws -> [String: String] {
        guard try await exists() else { return [:] }
        var out: [String: String] = [:]
        for row in try await storage.rowStore.query(table: Self.tableName, where: nil) {
            guard case .text(let key)? = row.values["key"], key.hasPrefix(FactQualityLevelSetting.keyPrefix),
                  case .text(let value)? = row.values["value"] else { continue }
            let kind = String(key.dropFirst(FactQualityLevelSetting.keyPrefix.count))
            if FactQualityLevelSetting.kinds.contains(kind) { out[kind] = value }
        }
        return out
    }

    /// Set `kind`'s quality level to the level `level` names, creating the
    /// table when absent; `now` stamps `updated_at`. Writing the default
    /// stores it like any level (the row then reads as set).
    ///
    /// - Throws: `FactQualityLevelError` (nothing written), or the storage error.
    func setQualityLevel(kind: String, level: String, now: Date) async throws {
        guard FactQualityLevelSetting.kinds.contains(kind) else { throw FactQualityLevelError.unknownKind(kind) }
        guard FactQualityLevelSetting.level(named: level) != nil else {
            throw FactQualityLevelError.invalidLevel(kind: kind, value: level)
        }
        try await write([(FactQualityLevelSetting.key(kind), level)], now: now)
    }
}
