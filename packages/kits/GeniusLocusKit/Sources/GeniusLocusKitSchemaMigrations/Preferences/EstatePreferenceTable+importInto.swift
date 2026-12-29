import PersistenceKitSchemaMigrations
import Foundation
import GeniusLocusKit

extension EstatePreferenceTable {
    public func importSettings(
        admission: SchemaUpgradeAdmission?, rows: [(EstatePreferenceRow, String)], now: Date
    ) async throws {
        try await requirePreferenceMigration(storage: storage, admission: admission)
        try await writeImportedSettings(rows, now: now)
    }

    func writeImportedSettings(_ rows: [(EstatePreferenceRow, String)], now: Date) async throws {
        guard rows.allSatisfy({ !EstatePreferenceRow.jevRows.contains($0.0) }) else {
            throw JevJudgeSettingError.jevRowNeedsJevSetter
        }
        try await write(rows.map { ($0.0.rawValue, $0.1) } + [(Self.settingsImportedKey, "1")], now: now)
    }
}
