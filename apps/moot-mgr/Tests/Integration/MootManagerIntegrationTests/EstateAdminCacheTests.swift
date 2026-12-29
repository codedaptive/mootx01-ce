// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// EstateAdminCacheTests.swift
//
// Admin storage uses the hot cache ON by default: the backing storage wraps
// the CachingRowStore LRU tier. Also covers the cache-OFF override and the
// provisioned estate's cache coherence on scratch data. The default resolver
// test, which hosts nothing, is in the unit target's EstateAdminCacheTests.swift.

import Testing
import Foundation
import PersistenceKit
import GeniusLocusKit
@testable import PersistenceKitSQLite
@testable import MootManager
@testable import MootManagerTestSupport

// A fixed creation instant keeps provisioning deterministic.
private let provisionNow = Date(timeIntervalSince1970: 1_765_000_000)

private func makeScratchEstatesDir() -> URL {
    FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-cache-\(UUID().uuidString)", isDirectory: true)
}

private func req(
    name: String = "CacheScratch",
    kind: String = "GLK",
    backend: String = "InMemory",
    owner: String = "cache-tests"
) -> EstateAdminRequest {
    EstateAdminRequest(
        estateName: name,
        kind: kind,
        backend: backend,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: "None",
        owner: owner
    )
}

@Suite("EstateAdmin — hot cache")
struct EstateAdminCacheTests {

    // MARK: - Live estate wraps CachingRowStore (cache ON)

    @Test("provision with cache ON → SQLite backing storage wraps CachingRowStore")
    func sqliteLiveEstateIsCaching() async throws {
        // Explicit cache-ON config (the live default), independent of the
        // ambient process environment so the test is deterministic.
        let directory = makeScratchEstatesDir()
        let admin = makeTestAdmin(
            estatesDirectory: directory,
            cacheConfig: EstateCacheConfig(
                enabled: true, ceilingBytes: 64 * 1024 * 1024,
                sensitivityThreshold: 2),
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: directory)
        )
        let storage = try await admin.makeStorage(backend: .sqlite).storage
        let key: String? = try await hostTestRow(admin, name: "CacheScratch", kind: .locusOnly, backend: .sqlite, storage: storage)
        let uuid = try #require(key)
        // The hosted backing storage wraps its rowStore in a CachingRowStore.
        #expect(await admin.backingStorageIsCaching(for: uuid) == true)
    }

    // Pin the live provision wiring: writes through the hosted kit must invalidate
    // reads through the storage retained in Provenance. An out-of-band SQL update
    // proves the retained read really hits the hot cache before the kit writes.
    @Test("cached SQLite read sees a write through the other row-store path")
    func sqliteCachedReadSeesWriteFromOtherPath() async throws {
        try await withSharedIntellectusLock { () async throws -> Void in
            let directory = makeScratchEstatesDir()
            defer { try? FileManager.default.removeItem(at: directory) }
            let admin = makeTestAdmin(
                estatesDirectory: directory,
                cacheConfig: EstateCacheConfig(
                    enabled: true, ceilingBytes: 64 * 1024 * 1024,
                    sensitivityThreshold: 2),
                postureSource: .encrypted,
                keychainService: testEstateKeyService(for: directory)
            )
            let result = try await admin.provision(req(kind: "LocusOnly", backend: "SQLite"), now: provisionNow)
            let estateUUID = try #require(result.estateUUID)
            #expect(await admin.backingStorageIsCaching(for: estateUUID) == true as Bool)

            let (kit, handle) = try #require(await admin.hostedEstate(for: estateUUID))
            do {
                let storage = try #require(await admin.backingStorage(for: estateUUID) as? SQLiteStorage)
                let retainedSide = storage.rowStore
                try #require(retainedSide is CachingRowStore)
                let captureInstant = Date(timeIntervalSince1970: 1_767_225_600)
                let drawer = try await kit.capture(handle, CaptureFrame(
                    content: "A drawer for the provisioned estate's cache regression test.",
                    channel: .typed,
                    room: "cache-tests",
                    latticeAnchor: .udc("000"),
                    addedBy: "cache-tests",
                    embeddingModelID: "test-model-v1"
                ), now: captureInstant)
                let id = try #require(UUID(uuidString: drawer.id))
                try #require(drawer.id == id.uuidString)
                // Only UUID-valued equality enters the hot tier; .text would bypass it.
                let predicate = StoragePredicate.eq(Column(table: "drawers", name: "id"), .uuid(id))
                let connection = await storage.backend.connection

                // Capture emits several asynchronous invalidations. Reset and re-warm
                // until a raw SQL write stays invisible to the retained cache read.
                // exec bypasses the observer, and the direct SELECT proves SQL changed.
                var sawCacheHit = false
                for attempt in 0..<10 {
                    try #require(try await kit.setSSCFacts(in: handle, "before", for: drawer.id, now: captureInstant) == 1 as Int)
                    try await Task.sleep(for: Duration.milliseconds(10))
                    let before = try await retainedSide.query(table: "drawers", where: predicate)
                    try #require(before.count == 1 as Int)
                    try #require(before.first?["ssc_facts"] == TypedValue.text("before"))

                    let outOfBand = "oob-\(attempt)"
                    try connection.exec("UPDATE drawers SET ssc_facts='\(outOfBand)' WHERE id='\(id.uuidString)'")
                    let persisted = try connection.prepare("SELECT ssc_facts FROM drawers WHERE id='\(id.uuidString)'")
                    defer { persisted.finalize() }
                    try #require(try persisted.step())
                    try #require(persisted.columnText(0) == outOfBand)

                    let cached = try await retainedSide.query(table: "drawers", where: predicate)
                    try #require(cached.count == 1 as Int)
                    if cached.first?["ssc_facts"] == .text("before") {
                        sawCacheHit = true
                        break
                    }
                    #expect(cached.first?["ssc_facts"] == TypedValue.text(outOfBand))
                }
                try #require(sawCacheHit, "the UUID lookup must hit the retained row cache before the kit write")

                try #require(try await kit.setSSCFacts(in: handle, "after", for: drawer.id, now: captureInstant) == 1 as Int)
                let after = try await retainedSide.query(table: "drawers", where: predicate)
                #expect(after.count == 1 as Int)
                #expect(after.first?["ssc_facts"] == TypedValue.text("after"))
            } catch {
                try? await kit.close(handle)
                throw error
            }
            try await kit.close(handle)
        }
    }

    @Test("provision with cache ON → InMemory backing storage wraps CachingRowStore")
    func inMemoryLiveEstateIsCaching() async throws {
        let directory = makeScratchEstatesDir()
        let admin = makeTestAdmin(
            estatesDirectory: directory,
            cacheConfig: EstateCacheConfig(
                enabled: true, ceilingBytes: 8 * 1024 * 1024,
                sensitivityThreshold: 2),
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: directory)
        )
        let storage = try await admin.makeStorage(backend: .inMemory).storage
        let key: String? = try await hostTestRow(admin, name: "CacheScratch", kind: .locusOnly, backend: .inMemory, storage: storage)
        let uuid = try #require(key)
        #expect(await admin.backingStorageIsCaching(for: uuid) == true)
    }

    // MARK: - Override: cache OFF reverts to bare row store

    @Test("provision with cache OFF → backing storage does NOT wrap CachingRowStore")
    func cacheDisabledRevertsToBareStore() async throws {
        let directory = makeScratchEstatesDir()
        let admin = makeTestAdmin(
            estatesDirectory: directory,
            cacheConfig: .disabled,
            postureSource: .encrypted,
            keychainService: testEstateKeyService(for: directory)
        )
        let storage = try await admin.makeStorage(backend: .sqlite).storage
        let key: String? = try await hostTestRow(admin, name: "CacheScratch", kind: .locusOnly, backend: .sqlite, storage: storage)
        let uuid = try #require(key)
        #expect(await admin.backingStorageIsCaching(for: uuid) == false)
    }
}
