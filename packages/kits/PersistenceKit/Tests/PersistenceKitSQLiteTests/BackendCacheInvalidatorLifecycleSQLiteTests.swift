// BackendCacheInvalidatorLifecycleSQLiteTests.swift
//
// SPEC B-14 (backend wiring) on SQLiteStorage, lifecycle (T3, T4). With caching
// disabled the storage holds no CacheInvalidator. With caching enabled, init starts
// one before it returns. close() cancels it.
//
// The seams are the internal `cacheInvalidator` field on SQLiteStorage, reached
// through `@testable import`, and `package var isCancelled` on CacheInvalidator.
// CacheInvalidator lives in module PersistenceKit, which this file imports without
// `@testable`, so its seam is `package` (visible to every target of this package),
// not internal. The behaviour tests (T1, T2) are in
// BackendCacheInvalidatorSQLiteTests.swift.

import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("BackendCacheInvalidatorLifecycleSQLiteTests", .persistenceScratchDirectory)
struct BackendCacheInvalidatorLifecycleSQLiteTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    private static let schema = SchemaDeclaration(
        kitID: "BackendCacheInvalidatorLifecycle",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// T3 (R-14). Caching disabled: the storage holds no invalidator. Caching
    /// enabled: init has started one.
    @Test("R-14: caching disabled starts no CacheInvalidator; caching enabled starts one")
    func cachingDisabledStartsNoInvalidator() throws {
        let disabled = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("lifecycle-disabled.sqlite"), busyTimeout: 5.0)
            // cacheConfig defaults to .disabled
        ))
        #expect(disabled.cacheInvalidator == nil, "caching disabled: the storage must hold no CacheInvalidator")

        let enabled = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("lifecycle-enabled.sqlite"), busyTimeout: 5.0),
            cacheConfig: Self.cacheConfig
        ))
        #expect(enabled.cacheInvalidator != nil, "caching enabled: init must have started a CacheInvalidator")
    }

    /// T4 (R-14). close() cancels the invalidator the storage started at init.
    @Test("R-14: close() cancels the CacheInvalidator")
    func closeStopsInvalidator() async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("lifecycle-close.sqlite"), busyTimeout: 5.0),
            cacheConfig: Self.cacheConfig
        ))
        try await storage.open(schema: Self.schema)
        let invalidator = try #require(storage.cacheInvalidator)
        #expect(!invalidator.isCancelled, "a live invalidator is not cancelled before close()")
        await storage.close()
        #expect(invalidator.isCancelled, "close() must cancel the invalidator")
    }
}
