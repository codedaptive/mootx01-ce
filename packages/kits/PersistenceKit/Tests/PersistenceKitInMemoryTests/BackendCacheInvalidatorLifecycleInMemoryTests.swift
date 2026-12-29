// BackendCacheInvalidatorLifecycleInMemoryTests.swift
//
// SPEC B-14 (backend wiring) on InMemoryStorage, lifecycle (T3, T4). With caching
// disabled the storage holds no CacheInvalidator. With caching enabled, init starts
// one before it returns. close() cancels it.
//
// The seams are the internal `cacheInvalidator` field on InMemoryStorage, reached
// through `@testable import`, and `package var isCancelled` on CacheInvalidator.
// CacheInvalidator lives in module PersistenceKit, which this file imports without
// `@testable`, so its seam is `package` (visible to every target of this package),
// not internal. The behaviour tests (T1, T2) are in
// BackendCacheInvalidatorInMemoryTests.swift.

import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitInMemory

@Suite("BackendCacheInvalidatorLifecycleInMemoryTests")
struct BackendCacheInvalidatorLifecycleInMemoryTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    private static let schema = SchemaDeclaration(
        kitID: "BackendCacheInvalidatorInMemLifecycle",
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
    func cachingDisabledStartsNoInvalidator() {
        let disabled = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
            // cacheConfig defaults to .disabled
        ))
        #expect(disabled.cacheInvalidator == nil, "caching disabled: the storage must hold no CacheInvalidator")

        let enabled = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory,
            cacheConfig: Self.cacheConfig
        ))
        #expect(enabled.cacheInvalidator != nil, "caching enabled: init must have started a CacheInvalidator")
    }

    /// T4 (R-14). close() cancels the invalidator the storage started at init.
    @Test("R-14: close() cancels the CacheInvalidator")
    func closeStopsInvalidator() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory,
            cacheConfig: Self.cacheConfig
        ))
        try await storage.open(schema: Self.schema)
        let invalidator = try #require(storage.cacheInvalidator)
        #expect(!invalidator.isCancelled, "a live invalidator is not cancelled before close()")
        await storage.close()
        #expect(invalidator.isCancelled, "close() must cancel the invalidator")
    }
}
