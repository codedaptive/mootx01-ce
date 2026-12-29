import CryptoKit
import Foundation
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

// GrantWireFormMigrationTests: the migration chain carries the hop's unreadable grant ids out in
// its preparation.

extension GrantWireFormMigrationTests {
    @Test("the migration chain carries the hop's unreadable grant ids out in its preparation")
    func chainReportsUnreadableGrantIDs() async throws {
        let (directory, url) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let kit = GeniusLocusKit()
        let (handle, storage, unreadableID) = try await chainEstate(kit, url, unreadable: true)
        let preparation = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(preparation.format == .current)
        #expect(preparation.grantUnreadableIDs == [try #require(unreadableID).uuidString],
                "the chain names the grant the owner must re-issue")
        // A second prepare finds the estate current; the hop does not run again.
        let again = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(again.grantUnreadableIDs.isEmpty)
        try await kit.close(handle)
        await storage.close()
    }

    @Test("a clean 1.16 estate runs the chain with no unreadable grant ids")
    func chainReportsNoUnreadableGrantIDsForCleanEstate() async throws {
        let (directory, url) = try temporaryURL()
        defer { try? FileManager.default.removeItem(at: directory) }
        let kit = GeniusLocusKit()
        let (handle, storage, _) = try await chainEstate(kit, url, unreadable: false)
        let preparation = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(preparation.format == .current)
        #expect(preparation.grantUnreadableIDs.isEmpty)
        try await kit.close(handle)
        await storage.close()
    }
}
