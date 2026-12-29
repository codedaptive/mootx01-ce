#if GLK_MIGRATION_V1_4_TO_V1_5

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

extension StorageLedgerKitIDMigrationTests {

    @Test
    func renamedStoreOpensMigratedSQLiteEstateWithoutReplayingItsLadder() async throws {
        let migrated = try await sqliteVectorStateAfterWire(prepareFirst: true)
        #expect(migrated.rows == 1)
        #expect(migrated.generation == 3)
        #expect(migrated.newVersion == VectorStore.schemaDeclaration.version)
        #expect(migrated.oldVersion == 0)

        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "SynapseKit", storedVersion: 0, declaredVersion: VectorStore.schemaDeclaration.version)) {
            _ = try await sqliteVectorStateAfterWire(prepareFirst: false)
        }
    }
}

#endif // GLK_MIGRATION_V1_4_TO_V1_5
