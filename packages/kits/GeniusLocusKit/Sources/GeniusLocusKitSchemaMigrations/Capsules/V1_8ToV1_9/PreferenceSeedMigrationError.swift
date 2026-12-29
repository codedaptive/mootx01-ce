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
import os.log

/// Errors thrown by the preference-seed migration capsule.
public enum PreferenceSeedMigrationError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    /// The estate's storage backend could not be accessed.
    case storageUnavailable(reason: String)
    /// A preference could not be written.
    case settingWriteFailed(reason: String)
    /// The `recall_ratings` table could not be created.
    case tableCreateFailed(reason: String)
    /// The estate-format stamp could not be written.
    case stampFailed(reason: String)

    public var description: String {
        switch self {
        case let .storageUnavailable(reason):
            return "preference-seed migration: storage unavailable — \(reason)"
        case let .settingWriteFailed(reason):
            return "preference-seed migration: setting write failed — \(reason)"
        case let .tableCreateFailed(reason):
            return "preference-seed migration: recall_ratings table create failed — \(reason)"
        case let .stampFailed(reason):
            return "preference-seed migration: estate-format stamp failed — \(reason)"
        }
    }
}
#endif
