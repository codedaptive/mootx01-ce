#if GLK_MIGRATION_V1_8_TO_V1_9
// GLK estate-format 1.8 → 1.9 migration capsule.
//
// Seeds the five estate preferences (`consolidation`, `contradiction_sweep`,
// `cross_encoder_routing`, `maintenance`, `adaptive_recall`) as `"on"` when
// absent (opt-out model, on by default; GENIUSLOCUSKIT_SPEC I-28), and
// creates the `recall_ratings` table when absent. Existing values are never
// overwritten.
//
// Enabled by the MigrationV1_8ToV1_9 / MigrationFloor1_0 / MigrationFloor1_1 /
// MigrationFloor1_2 / MigrationFloor1_3 / MigrationFloor1_4 / MigrationFloor1_5 /
// MigrationFloor1_6 / MigrationFloor1_7 / MigrationFloor1_8 Swift package traits and the
// GLK_MIGRATION_V1_8_TO_V1_9 compile-time define.
//
// Migration steps (all idempotent):
//   1. Seed each preference when absent: for every `EstatePreferenceKey`
//      except `.factExtraction` (seeded by the 1.7 → 1.8 capsule), write
//      `"on"` to the preferences table only when neither the table nor the
//      estate manifest holds a value for the key. An estate that already
//      carries a value keeps it. A value an older build left in the manifest
//      counts as held: the upgrade's manifest fold carries it into the table
//      after this step and keeps a value the table already holds, so a seed
//      written first would override the user's stored choice.
//   2. Create the `recall_ratings` table when absent by applying LocusKit's
//      `RecallRating.schema` — the one declaration of the table, the same
//      value `DrawerStore` applies on first use on a fresh estate — through
//      the storage schema ladder.
//   3. Stamp the estate format v1_9.
//
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import os.log

private let log = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "GeniusLocusKit"
)

package extension GeniusLocusKit {

    /// The preference keys the 1.8 → 1.9 capsule seeds: every key except
    /// `.factExtraction` (seeded by the 1.7 → 1.8 capsule) and `.factExtractor`
    /// (absent reads as `.nuextract`; no seeding capsule for the extractor choice).
    static var preferenceSeedKeys: [EstatePreferenceKey] {
        // The switches that default on. `fact_extraction` has its own
        // capsule, `fact_extractor` is an engine choice, and the chest
        // switches (ADR-027) default off and are never seeded.
        EstatePreferenceKey.allCases.filter { $0 != .factExtraction && $0.defaultValue == .on }
    }

    func runPreferenceSeedMigration(
        handle: EstateHandle,
        admission: SchemaUpgradeAdmission?,
        now: Date
    ) async throws {
        _ = try requireSchemaUpgradeAdmission(admission)
        let storage: any Storage
        do { storage = try migrationStorage(for: handle) }
        catch {
            throw PreferenceSeedMigrationError.storageUnavailable(
                reason: "no storage registered for estate: \(errorText(error))")
        }

        // Step 1: seed each key as "on" in the preferences table only when
        // neither the table (a row, readable or not) nor the estate manifest
        // holds it. An estate that already carries a value — including `.off`
        // — keeps it; a manifest value an older build left is carried by the
        // upgrade's manifest fold after this step, which keeps a value the
        // table already holds, so a seed here would override it. The reads
        // must propagate errors: collapsing a storage failure into "not held"
        // would silently write "on" over an estate that holds "off".
        var seeded = 0
        for key in Self.preferenceSeedKeys {
            let held: Bool
            do {
                // A table row counts as held whether or not its value reads.
                if try await preferenceTable(for: handle).holdsRow(key.rawValue) {
                    held = true
                } else {
                    held = try await meta(in: handle, key: key.rawValue) != nil
                }
            } catch {
                throw PreferenceSeedMigrationError.storageUnavailable(
                    reason: "\(key.rawValue) key read failed: \(errorText(error))")
            }
            if !held {
                do {
                    try await provisionPreference(key, .on, for: handle, now: now)
                    seeded += 1
                } catch {
                    throw PreferenceSeedMigrationError.settingWriteFailed(
                        reason: "\(key.rawValue): \(errorText(error))")
                }
            }
        }

        do {
            try await migrateSchema(of: storage, to: RecallRatingsSchema.schemaDeclaration, admission: admission)
        } catch {
            throw PreferenceSeedMigrationError.tableCreateFailed(reason: errorText(error))
        }

        // Step 3: advance the estate format to v1_9.
        do {
            try await EstateFormatStore(storage: storage).stamp(.v1_9, now: now)
            log.info("GLK 1.8→1.9 migration complete (\(seeded, privacy: .public) preferences seeded)")
        } catch {
            throw PreferenceSeedMigrationError.stampFailed(reason: errorText(error))
        }
    }
}
#endif
