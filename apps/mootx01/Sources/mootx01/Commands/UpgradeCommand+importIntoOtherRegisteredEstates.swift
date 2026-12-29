import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations

extension UpgradeCommand {
    static func importIntoOtherRegisteredEstates(
        besides estate: EstateRecord, records: [EstateRecord], settingsDirectory: URL,
        table: EstatePreferenceTable, admission: SchemaUpgradeAdmission, now: Date
    ) async throws -> [String] {
        #if os(macOS)
        guard estate.kind == .registered else { return [] }
        let moved = try await PreferenceTableMigration.movedValues(
            settingsDirectory: settingsDirectory, table: table, admission: admission)
        guard !moved.isEmpty else { return [] }
        var waiting: [String] = []
        for record in records where record.kind == .registered && record.name != estate.name {
            guard FileManager.default.fileExists(atPath: record.databaseURL.path) else {
                waiting.append(record.name)
                continue
            }
            let encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: record).encryption
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0), encryptionConfig: encryption))
            do {
                _ = try await PreferenceTableMigration.importInto(
                    EstatePreferenceTable(storage: storage), admission: admission, values: moved, now: now)
            } catch let PreferenceTableMigrationError.migrationRequired(cause) {
                await storage.close()
                throw StepRefusal.estateNeedsUpgrade(name: record.name, cause: cause.description)
            } catch {
                await storage.close()
                throw error
            }
            await storage.close()
        }
        return waiting
        #else
        return []
        #endif
    }
}
