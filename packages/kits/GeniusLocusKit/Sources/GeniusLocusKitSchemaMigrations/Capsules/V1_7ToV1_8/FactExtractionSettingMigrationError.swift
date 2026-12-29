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

/// Errors thrown by the fact-extraction-setting migration capsule.
public enum FactExtractionSettingMigrationError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    /// The estate's storage backend could not be accessed.
    case storageUnavailable(reason: String)
    /// The setting could not be written.
    case settingWriteFailed(reason: String)
    /// The estate-format stamp could not be written.
    case stampFailed(reason: String)

    public var description: String {
        switch self {
        case let .storageUnavailable(reason):
            return "fact-extraction-setting migration: storage unavailable — \(reason)"
        case let .settingWriteFailed(reason):
            return "fact-extraction-setting migration: setting write failed — \(reason)"
        case let .stampFailed(reason):
            return "fact-extraction-setting migration: estate-format stamp failed — \(reason)"
        }
    }
}
#endif
