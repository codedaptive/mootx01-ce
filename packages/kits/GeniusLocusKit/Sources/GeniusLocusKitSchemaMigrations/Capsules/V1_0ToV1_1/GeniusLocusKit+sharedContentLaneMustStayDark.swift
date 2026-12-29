#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+sharedContentLaneMustStayDark.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

package extension GeniusLocusKit {
    func sharedContentLaneMustStayDark(
        storage: any Storage, admission: SchemaUpgradeAdmission?, wiredFingerprint: String? = nil
    ) async -> Bool {
        try? await migrateSchema(
            of: storage, to: SharedContentMigrationStore.schemaDeclaration, admission: admission)
        do {
            if let record = try await SharedContentMigrationStore(storage: storage).load() {
                if record.state.ordinal < SharedContentMigrationState.verified.ordinal {
                    return true
                }
                if let wiredFingerprint, record.ensembleFingerprint != wiredFingerprint {
                    return true
                }
                return false
            }
        } catch { return true }
        do {
            if try await EstateFormatStore(storage: storage).readIfPresent() == .current {
                return false
            }
        } catch { return true }
        do {
            return try await SharedContentMigrationDetection.detectLegacyLayout(
                storage: storage) != nil
        } catch { return true }
    }
}
#endif
