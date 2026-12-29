import Foundation
import PersistenceKit

extension EstatePreferenceTable {
    package static let settingsImportedKey = "preferences.settings_imported"

    /// Whether the estate already took the settings file's values (or never
    /// needs them).
    public func settingsImported() async throws -> Bool {
        guard try await exists() else { return false }
        let rows = try await storage.rowStore.query(table: Self.tableName,
            where: .eq(Column(table: Self.tableName, name: "key"), .text(Self.settingsImportedKey)))
        return !rows.isEmpty
    }

    /// Record that the estate needs no settings import (a new estate).
    public func markSettingsImported(now: Date) async throws {
        try await write([(Self.settingsImportedKey, "1")], now: now)
    }
}
