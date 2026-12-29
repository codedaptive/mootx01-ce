// EstateAdminProvisionNowTests.swift
//
// Swift twin of rust/tests/integration/estate_admin_provision_now_tests.rs: provision
// stamps the manifest with the caller's `now` floored to whole seconds. It is an
// integration test because it reopens a real SQLite estate file.

#if canImport(Security)
import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

@Suite("EstateAdmin — provision timestamp")
struct EstateAdminProvisionNowTests {
    // Rust's sqlite_provision_stamps_manifest_created_at_with_callers_now pins 1_765_000_000_000 ms.
    @Test("SQLite provision retains whole-second manifest timestamps after reopen",
          arguments: [1_765_000_000.0, 1_765_000_000.75])
    func sqliteProvisionStampsManifestCreatedAtWithCallersNow(seconds: Double) async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                let fixedNow = Date(timeIntervalSince1970: 1_765_000_000)
                let suppliedNow = Date(timeIntervalSince1970: seconds)
                let file = try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    let admin = makeAdmin(fx, posture: .defaultEstate)
                    let result = try await admin.provision(
                        provisionRequest(backend: "SQLite", name: "TimestampScratch"), now: suppliedNow)
                    #expect(result.ok)
                    let names = estateFileNames(in: fx.estates)
                    try #require(names.count == 1)
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    let storage = try SQLiteStorage(configuration: EstateConfiguration(
                        estateID: UUID(), backend: .sqlite(url: file)))
                    let store = try await DrawerStore(storage: storage, frozen: true, now: fixedNow)
                    let manifest = try await store.readManifest()
                    #expect(manifest.createdAt == fixedNow)
                    #expect(manifest.lastModified == fixedNow)
                    await storage.close()
                    return file
                }

                let storage = try SQLiteStorage(configuration: EstateConfiguration(
                    estateID: UUID(), backend: .sqlite(url: file)))
                let store = try await DrawerStore(
                    storage: storage, now: Date(timeIntervalSince1970: 1_765_086_400))
                let manifest = try await store.readManifest()
                #expect(manifest.createdAt == fixedNow)
                #expect(manifest.lastModified == fixedNow)
                await storage.close()
            }
        }
    }
}
#endif
