// BackendCacheInvalidatorLifecyclePostgreSQLTests.swift
//
// SPEC B-14 (backend wiring) on PostgreSQLStorage, lifecycle (T3, T4): the
// PostgreSQL twin of BackendCacheInvalidatorLifecycleInMemoryTests.swift and
// BackendCacheInvalidatorLifecycleSQLiteTests.swift. With caching disabled the
// storage holds no CacheInvalidator. With caching enabled, init starts one before
// it returns, over the registry's all-tables stream. close() cancels the
// invalidator and finishes the registry's row and blob streams.
//
// These cases need no server. PostgreSQLStorage.init only builds the connection
// pool and does not connect, and these cases never open the storage. So they run
// without POSTGRES_TEST_URL. Each storage is closed, which shuts the pool's event
// loop group down.
//
// The seams are the internal `cacheInvalidator` field on PostgreSQLStorage, reached
// through `@testable import`, and `package var isCancelled` on CacheInvalidator.
// The behaviour of the invalidator itself is covered by the InMemory and SQLite
// files, not here.

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import Testing

@Suite("BackendCacheInvalidatorLifecyclePostgreSQLTests")
struct BackendCacheInvalidatorLifecyclePostgreSQLTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    /// A connection string that is never dialled: these cases build the storage and
    /// never open it, so the pool never connects.
    private static let unusedConnectionString = "postgresql://127.0.0.1:1/unused"

    private static func configuration(cacheConfig: EstateCacheConfig = .disabled) -> EstateConfiguration {
        EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: unusedConnectionString),
            cacheConfig: cacheConfig
        )
    }

    /// T3 (R-14). Caching disabled: the storage holds no invalidator. Caching
    /// enabled: init has started one.
    @Test("R-14: caching disabled starts no CacheInvalidator; caching enabled starts one")
    func cachingDisabledStartsNoInvalidator() async {
        let disabled = PostgreSQLStorage(configuration: Self.configuration())
        #expect(disabled.cacheInvalidator == nil, "caching disabled: the storage must hold no CacheInvalidator")
        await disabled.close()

        let enabled = PostgreSQLStorage(configuration: Self.configuration(cacheConfig: Self.cacheConfig))
        #expect(enabled.cacheInvalidator != nil, "caching enabled: init must have started a CacheInvalidator")
        await enabled.close()
    }

    /// T4 (R-14). close() cancels the invalidator the storage started at init.
    @Test("R-14: close() cancels the CacheInvalidator")
    func closeStopsInvalidator() async throws {
        let storage = PostgreSQLStorage(configuration: Self.configuration(cacheConfig: Self.cacheConfig))
        let invalidator = try #require(storage.cacheInvalidator)
        #expect(!invalidator.isCancelled, "a live invalidator is not cancelled before close()")
        await storage.close()
        #expect(invalidator.isCancelled, "close() must cancel the invalidator")
    }
}
