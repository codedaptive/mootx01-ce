import GeniusLocusKit
import Foundation
import LocusKit
import CorpusKitProviders
import PersistenceKitSchemaMigrations

extension GLKMigrationCatalog {
    /// Run the compiled capsules from `found` to the current format as one
    /// contiguous chain, in the order of the body. The `found <` tests select
    /// the capsules that run. Stamps 1.1 through 1.4 run the same chain from
    /// 1.4 -> 1.5 onward, because no capsule separates them: the 1.1 -> 1.2
    /// column is added by CorpusKit's own ladder at open, schema v19 has no
    /// 1.2 -> 1.3 column, and the 1.3 -> 1.4 setting belongs to the retired
    /// index composition policy. A 1.0 estate also runs the 1.0 -> 1.1
    /// capsule, ahead of the 1.4 -> 1.5 stamp. The 1.4 -> 1.5 ledger rewrite
    /// runs before every older capsule, because the 1.0 -> 1.1 capsule opens
    /// the vector store and its ladder must find its row under the new id.
    /// The 1.17 -> 1.18 tombstone shared-rows hop runs for a stamp below 1.18;
    /// the 1.18 -> 1.19 posture-declaration stamp hop follows it and is the last
    /// write of the chain. A build that compiles no chain reaching the current
    /// format cannot serve a historical estate at all.
    static func runCompiledChain(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        from found: EstateFormatVersion,
        admission: SchemaUpgradeAdmission?,
        now: Date
    ) async throws -> GLKMigrationPreparation {
        #if GLK_MIGRATION_V1_18_TO_V1_19
        var migrated = false
        var migrationState: String? = nil
        #if GLK_MIGRATION_V1_10_TO_V1_11
        if found < .v1_11 {
        #if GLK_MIGRATION_V1_9_TO_V1_10
        if found < .v1_10 {
        #if GLK_MIGRATION_V1_8_TO_V1_9
        #if GLK_MIGRATION_V1_7_TO_V1_8
        #if GLK_MIGRATION_V1_6_TO_V1_7
        #if GLK_MIGRATION_V1_5_TO_V1_6
        #if GLK_MIGRATION_V1_4_TO_V1_5
        _ = try await kit.rewriteStorageLedgerKitIDs(handle: handle)
        #if GLK_MIGRATION_V1_0_TO_V1_1
        if found < .v1_1 {
            let report = try await kit.runSharedContentMigration(handle: handle, admission: admission, now: now)
            migrated = report.legacyChunkCount > 0
            migrationState = report.state.rawValue
        }
        #endif
        if found < .v1_5 { try await kit.runStorageLedgerKitIDMigration(handle: handle, now: now) }
        #endif
        if found < .v1_6 { try await kit.runIndexCompositionColumnDropMigration(handle: handle, admission: admission, now: now) }
        #endif
        if found < .v1_7 {
            try await kit.runWholeRecordFloatVacuumMigration(handle: handle, admission: admission, now: now)
        }
        #endif
        if found < .v1_8 {
            try await kit.runFactExtractionSettingMigration(handle: handle, now: now)
        }
        #endif
        if found < .v1_9 { try await kit.runPreferenceSeedMigration(handle: handle, admission: admission, now: now) }
        #endif
        let matrixMigrated = try await kit.runMatrixRecordMigration(handle: handle, admission: admission, now: now)
        if matrixMigrated {
            migrated = true
            migrationState = "complete"
        }
        }
        #endif
        try await kit.runFactDerivationMigration(handle: handle, admission: admission, now: now)
        }
        #endif
        #if GLK_MIGRATION_V1_11_TO_V1_12
        if found < .v1_12 { try await kit.runWingLexiconMigration(handle: handle, admission: admission, now: now) }
        #endif
        #if GLK_MIGRATION_V1_12_TO_V1_13
        if found < .v1_13 { try await kit.runFactCanonicalValueMigration(handle: handle, admission: admission, now: now) }
        #endif
        #if GLK_MIGRATION_V1_13_TO_V1_14
        if found < .v1_14 { try await kit.runDerivationCoordinationMigration(handle: handle, admission: admission, now: now) }
        #endif
        #if GLK_MIGRATION_V1_14_TO_V1_15
        if found < .v1_15 { try await kit.runTemplateMaskMigration(handle: handle, admission: admission, now: now) }
        #endif
        #if GLK_MIGRATION_V1_15_TO_V1_16
        if found < .v1_16 { try await kit.runDerivationQualityRankMigration(handle: handle, admission: admission, now: now) }
        #endif
        var grantUnreadableIDs: [String] = []
        #if GLK_MIGRATION_V1_16_TO_V1_17
        if found < .v1_17 {
            grantUnreadableIDs = try await kit.runGrantWireFormMigration(
                handle: handle, admission: admission, now: now).unreadableIDs
        }
        #endif
        #if GLK_MIGRATION_V1_17_TO_V1_18
        if found < .v1_18 {
            try await kit.runTombstoneSharedRowsMigration(handle: handle, admission: admission, now: now)
            migrated = true
        }
        #endif
        try await kit.runPostureDeclarationStampMigration(handle: handle, now: now)
        try await GeniusLocusKitSchema.attachRecordedSourceStoreDeclarations(
            on: try await kit.migrationStorage(for: handle))
        return GLKMigrationPreparation(
            format: .current,
            migrated: migrated,
            migrationState: migrationState,
            grantUnreadableIDs: grantUnreadableIDs)
        #else
        throw GLKMigrationCatalogError.noHistoricalMigrationsCompiled(current: .current)
        #endif
    }
}
