// CacheInvalidatorSubscribeFirstTests.swift
//
// K-258 (PERSISTENCEKIT_SPEC B-11) for CacheInvalidator on SQLite: a delete
// written right after CacheInvalidator.init returns must evict the cached row.
// The race is timing-dependent, so the test is red only on the rounds where the
// detached consumer task loses it; 2,000 rounds of a real SQLite estate make it
// an integration test. The deterministic subscribe-before-return contract is in
// Tests/PersistenceKitSQLiteTests/CacheInvalidatorSubscribeFirstTests.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("CacheInvalidatorSubscribeFirstTests", .persistenceScratchDirectory)
struct CacheInvalidatorSubscribeFirstTests {
    /// Rounds. Set from the measured red rate on the unfixed code.
    private static let writeRounds = 2_000

    private static let schema = SchemaDeclaration(
        kitID: "CacheInvalidatorSubscribeFirst",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// R-14. A delete written right after init evicts the cached row
    /// on SQLite.
    @Test("R-14: a delete written right after CacheInvalidator init evicts the cached row")
    func deleteWrittenRightAfterInitEvictsCachedRow() async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url("subscribe-first.sqlite"), busyTimeout: 5.0)
            // cacheConfig defaults to .disabled, so storage.rowStore is the raw SQLite row store.
        ))
        try await storage.open(schema: Self.schema)
        let caching = CachingRowStore(
            backing: storage.rowStore,
            config: EstateCacheConfig(enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2)
        )

        for round in 1...Self.writeRounds {
            let id = UUID()
            let predicate = StoragePredicate.eq(Column(table: "things", name: "id"), .uuid(id))
            _ = try await storage.rowStore.insert(
                table: "things", values: ["id": .uuid(id), "name": .text("cached")]
            )
            // Populate the hot tier: a single-key read admits its row.
            let warm = try await caching.query(table: "things", where: predicate)
            guard warm.count == 1 else {
                Issue.record("round \(round) of \(Self.writeRounds): the warm-up read returned \(warm.count) rows, expected 1")
                break
            }

            let invalidator = CacheInvalidator(
                cache: caching,
                observer: storage.observer,
                tables: ["things"]
            )
            // No sleep or yield between init and the write.
            _ = try await storage.rowStore.delete(table: "things", where: predicate)
            #expect(await invalidator.waitForConsumedChanges(1), "the delete must be consumed")
            let evicted = try await caching.query(table: "things", where: predicate).isEmpty
            invalidator.cancel()

            if !evicted {
                Issue.record("round \(round) of \(Self.writeRounds): the cached row still reads back after a delete written right after CacheInvalidator init returned (the consumed delete did not evict it)")
                break
            }
        }

        await storage.close()
    }

}
