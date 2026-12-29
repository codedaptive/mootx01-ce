import PersistenceKitSchemaMigrations
import GeniusLocusKit
import FactExtractionKit
import Foundation
import MootProductIdentity

public enum PreferenceTableMigration {
    public struct Report: Equatable, Sendable {
        public let found: [EstatePreferenceRow]
        public let copied: [EstatePreferenceRow]
        public let removedFromSettings: Bool
    }

    public static func movedValues(
        settingsDirectory: URL, table: EstatePreferenceTable, admission: SchemaUpgradeAdmission?
    ) async throws -> [EstatePreferenceRow: String] {
        try await requirePreferenceMigration(storage: table.storage, admission: admission)
        return try readValues(settingsDirectory: settingsDirectory)
    }

    private static func readValues(settingsDirectory: URL) throws -> [EstatePreferenceRow: String] {
        let url = settingsDirectory.appendingPathComponent("config.json")
        guard FileManager.default.fileExists(atPath: url.path) else { return [:] }
        guard let data = try? Data(contentsOf: url) else { throw PreferenceTableMigrationError.unreadable }
        guard FactJSONKeys.wellFormed(data),
              let parsed = try? JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed) else {
            throw PreferenceTableMigrationError.notAnObject
        }
        guard !FactJSONKeys.hasDuplicate(data) else { throw PreferenceTableMigrationError.repeatsAKey }
        guard let root = parsed as? [String: Any] else { throw PreferenceTableMigrationError.notAnObject }
        var values: [EstatePreferenceRow: String] = [:]
        for moved in EstatePreferenceRow.movedFromSettings {
            guard let rawSection = root[moved.section] else { continue }
            guard let section = rawSection as? [String: Any] else {
                throw PreferenceTableMigrationError.sectionNotAnObject(moved.section)
            }
            guard let raw = section[moved.key] else { continue }
            guard let text = raw as? String else { throw PreferenceTableMigrationError.notAString(moved.row.rawValue) }
            values[moved.row] = text
        }
        return values
    }

    public static func importInto(
        _ table: EstatePreferenceTable, admission: SchemaUpgradeAdmission?,
        values: [EstatePreferenceRow: String], now: Date
    ) async throws -> [EstatePreferenceRow] {
        try await requirePreferenceMigration(storage: table.storage, admission: admission)
        return try await copyMissing(table, values: values, now: now)
    }

    private static func copyMissing(
        _ table: EstatePreferenceTable, values: [EstatePreferenceRow: String], now: Date
    ) async throws -> [EstatePreferenceRow] {
        guard try await !table.settingsImported() else { return [] }
        let held = try await table.values()
        let toCopy = EstatePreferenceRow.movedFromSettings.map(\.row).filter { values[$0] != nil && held[$0] == nil }
        try await table.writeImportedSettings(toCopy.compactMap { row in values[row].map { (row, $0) } }, now: now)
        return toCopy
    }

    public static func run(
        settingsDirectory: URL,
        table: EstatePreferenceTable,
        admission: SchemaUpgradeAdmission?,
        now: Date,
        mayRemoveFromSettings: @Sendable () async -> Bool
    ) async throws -> Report {
        try await requirePreferenceMigration(storage: table.storage, admission: admission)
        let values = try readValues(settingsDirectory: settingsDirectory)
        let toCopy = try await copyMissing(table, values: values, now: now)
        let found = EstatePreferenceRow.movedFromSettings.map(\.row).filter { values[$0] != nil }
        guard !found.isEmpty else { return Report(found: [], copied: toCopy, removedFromSettings: false) }
        guard await mayRemoveFromSettings() else { return Report(found: found, copied: toCopy, removedFromSettings: false) }
        var bySection: [(section: String, keys: [String])] = []
        for moved in EstatePreferenceRow.movedFromSettings where values[moved.row] != nil {
            if let index = bySection.firstIndex(where: { $0.section == moved.section }) {
                bySection[index].keys.append(moved.key)
            } else {
                bySection.append((moved.section, [moved.key]))
            }
        }
        do {
            for entry in bySection {
                try MootProductIdentity.Settings.removeValues(entry.keys, fromSection: entry.section,
                                                              configurationDirectory: settingsDirectory)
            }
        } catch let error as MootProductIdentity.Settings.WriteError {
            throw PreferenceTableMigrationError.unwritten(error.reason)
        }
        return Report(found: found, copied: toCopy, removedFromSettings: true)
    }
}
