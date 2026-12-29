#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: the status reads are read-only on an estate that never migrated.

extension SharedContentMigrationTests {
    /// The status reads are read-only: on an estate that never ran the
    /// migration (no record table) they report "not started" and leave the
    /// estate schema and the `_storagekit_migrations` ledger untouched. A
    /// frozen serve polls them through `moot_estate_status`, so a write here
    /// would leave a write-ahead file behind in a frozen estate.

    @Test func statusReadsDoNotCreateTheRecordTable() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scm-owner")
        let (storage, url) = try scratchStorage()
        defer { try? FileManager.default.removeItem(at: url) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        // Precondition: the open path did not create the record table.
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.count(
                table: "glk_shared_content_migration", where: nil)
        }
        let ledgerBefore = try await storage.rowStore.count(
            table: "_storagekit_migrations", where: nil)

        #expect(try await kit.sharedContentMigrationState(handle: handle) == nil)
        let status = try await kit.sharedContentReclaimStatus(handle: handle)
        #expect(status.state == nil)
        #expect(status.estimatedReclaimableBytes == nil)
        #expect(status.reclaimedBytes == nil)

        // Neither read created the table or added a ledger row.
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.count(
                table: "glk_shared_content_migration", where: nil)
        }
        #expect(try await storage.rowStore.count(
            table: "_storagekit_migrations", where: nil) == ledgerBefore)
        try await kit.close(handle)
    }
}

#endif
