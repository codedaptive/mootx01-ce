#if GLK_MIGRATION_V1_7_TO_V1_8
// GLK estate-format 1.7 → 1.8 migration capsule.
//
// Seeds `fact_extraction = "off"` in the preferences table when the key is
// absent (off by default). An existing value is never overwritten. The setting's presence is a stamped estate-format fact
// (GENIUSLOCUSKIT_SPEC I-27).
//
// Enabled by the MigrationV1_7ToV1_8 / MigrationFloor1_0 / MigrationFloor1_1 /
// MigrationFloor1_2 / MigrationFloor1_3 / MigrationFloor1_4 / MigrationFloor1_5 /
// MigrationFloor1_6 / MigrationFloor1_7 Swift package traits and the
// GLK_MIGRATION_V1_7_TO_V1_8 compile-time define.
//
// Migration steps (all idempotent):
//   1. Seed the setting when absent: write `fact_extraction = "off"` to the
//      preferences table only when neither the table nor the estate manifest
//      holds `fact_extraction`. A value an older build left in the manifest
//      counts as held: the upgrade's manifest fold carries it into the table
//      after this step, keeping any value the table already holds, so a seed
//      written first would override the user's stored choice.
//   2. Stamp the estate format v1_8.
//
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import os.log

private let log = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "GeniusLocusKit"
)

package extension GeniusLocusKit {

    func runFactExtractionSettingMigration(
        handle: EstateHandle,
        now: Date
    ) async throws {
        let storage: any Storage
        do { storage = try migrationStorage(for: handle) }
        catch {
            throw FactExtractionSettingMigrationError.storageUnavailable(
                reason: "no storage registered for estate: \(errorText(error))")
        }

        // Step 1: seed `fact_extraction = "off"` in the preferences table only
        // when neither the table (a row, readable or not) nor the estate
        // manifest holds the key; an existing value, `.on` or `.off`, is kept.
        // The reads must propagate errors: collapsing a storage failure into
        // nil would silently write "off" over an estate that holds a value.
        let held: Bool
        do {
            let key = EstatePreferenceKey.factExtraction.rawValue
            if try await preferenceTable(for: handle).holdsRow(key) {
                held = true
            } else {
                held = try await meta(in: handle, key: key) != nil
            }
        } catch {
            throw FactExtractionSettingMigrationError.storageUnavailable(
                reason: "fact_extraction key read failed: \(errorText(error))")
        }
        if !held {
            do {
                try await provisionPreference(.factExtraction, .off, for: handle, now: now)
            } catch {
                throw FactExtractionSettingMigrationError.settingWriteFailed(
                    reason: errorText(error))
            }
        }

        // Step 2: advance the estate format to v1_8.
        let seedAction = held ? "left at existing value" : "seeded"
        do {
            try await EstateFormatStore(storage: storage).stamp(.v1_8, now: now)
            log.info("GLK 1.7→1.8 migration complete (fact_extraction \(seedAction))")
        } catch {
            throw FactExtractionSettingMigrationError.stampFailed(reason: errorText(error))
        }
    }
}
#endif
